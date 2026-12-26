//! Pyramid fusion on the GPU: for each band of detail and each pixel, the frame with
//! the strongest detail there.
//!
//! Each frame is split into a Laplacian pyramid: bands of detail from fine to coarse,
//! plus a small blurred top. In every band, each pixel keeps the detail of whichever
//! frame has the most around it, and the tops are averaged. Collapsing the fused pyramid
//! gives the stacked image (Burt and Kolczynski, 1993).
//!
//! Only frames focused near a pixel compete for it, as the [`FocusGuide`] says. Far out
//! of focus, a bright object spreads over its surroundings as a large disc, whose edge
//! and noise can be stronger than the detail of a dark surface beneath. Picked, they
//! would leave a glow or a dark veil around the object.
//!
//! The finest levels are fused as a soft maximum instead of a hard pick. Picking the
//! strongest detail where every frame holds only noise would pick the noisiest frame;
//! weighting each frame by a high power of its strength still lets a sharp frame win,
//! but averages the noise of frames that are alike. [`Smoothing`] sets the power.
//!
//! Detail strength is measured as contrast against the frame's local brightness, so a
//! blurred highlight spreading into a dark area can't outweigh that area's own sharp
//! detail. And each frame is scaled to the reference frame's overall brightness first,
//! so detail taken from different frames matches in tone. The finished image is clamped
//! to the colours those frames show (see `color_range.rs`).

use std::iter;

use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{Buffer, BufferUsages, CommandEncoder};

use super::color_range::ColorRange;
use super::frame_gain::FrameGain;
use super::frame_pyramid::FramePyramid;
use super::fused_pyramid::{FusedLevel, FusedPyramid};
use super::fusion_pass::{FrameLevel, FusionPass};
use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::pyramid_levels::pyramid_level_sizes;
use super::pyramid_pass::{Combine, PyramidPass};
use super::top_mean::{FrameTop, TopMean};
use crate::raster::{ImageSize, LinearImage};
use crate::stack::{FocusGuide, Smoothing};

/// Fuses frames one at a time into a Laplacian pyramid on the GPU.
pub(crate) struct PyramidFusion {
    pass: PyramidPass,
    fusion: FusionPass,
    frame_pyramid: FramePyramid,
    gain: FrameGain,
    top_mean: TopMean,
    range: ColorRange,
    /// Per level, the frame in focus at each pixel.
    guides: Vec<Buffer>,
    /// Detail strength is raised to this power to weight the soft maximum.
    soft_power: f32,
    fused: FusedPyramid,
    /// The size of the frames, which is the full-size level's.
    size: ImageSize,
    frame_count: u32,
}

impl PyramidFusion {
    /// Compiles the shaders and allocates the pyramids for frames of `size`: about
    /// 3.7 times a frame's size, 1.2 GB for 20 MP. The finest levels are averaged as
    /// much as `smoothing` says, and `guide` tells which frames count where.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when a level doesn't fit in a GPU buffer.
    pub(crate) fn new(
        gpu: &GpuContext,
        size: ImageSize,
        smoothing: Smoothing,
        guide: &FocusGuide,
    ) -> Result<Self, GpuError> {
        let sizes = pyramid_level_sizes(size);
        let top_size = *sizes.last().expect("a pyramid always has a top level");
        let guides = guide
            .at_sizes(&sizes)
            .iter()
            .map(|frames| {
                gpu.device().create_buffer_init(&BufferInitDescriptor {
                    label: Some("focus guide"),
                    contents: bytemuck::cast_slice(frames.values()),
                    usage: BufferUsages::STORAGE,
                })
            })
            .collect();
        Ok(Self {
            pass: PyramidPass::new(gpu),
            fusion: FusionPass::new(gpu),
            frame_pyramid: FramePyramid::new(gpu, &sizes)?,
            gain: FrameGain::new(gpu, top_size)?,
            top_mean: TopMean::new(gpu, top_size)?,
            range: ColorRange::new(gpu, size)?,
            guides,
            soft_power: smoothing.soft_power(),
            fused: FusedPyramid::new(gpu, &sizes)?,
            size,
            frame_count: 0,
        })
    }

    /// Records fusing `frame`, the stack's frame `index`, in. `frame` is overwritten
    /// with its finest detail.
    ///
    /// # Panics
    ///
    /// Panics if `frame` differs in size from the pyramid, which is a bug in the caller.
    pub(crate) fn encode_add(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        index: u16,
        frame: &GpuImage,
    ) {
        assert_eq!(
            frame.size(),
            self.size,
            "the frame must match the pyramid's size"
        );
        self.frame_count += 1;
        self.frame_pyramid
            .encode_reduce(gpu, encoder, &self.pass, frame);
        let frame_levels: Vec<&GpuImage> = iter::once(frame)
            .chain(self.frame_pyramid.upper_levels())
            .collect();
        let frame_top = *frame_levels
            .last()
            .expect("a pyramid always has a top level");
        if self.frame_count == 1 {
            self.gain.encode_set_reference(encoder, frame_top);
        }
        self.gain.encode(gpu, encoder, frame_top);
        // Before the frame turns into detail below. Level 1 is half size, like the range.
        self.range.encode_add(
            gpu,
            encoder,
            index,
            frame,
            self.gain.value(),
            &self.guides[1],
        );

        // From the bottom up: each level turns into detail while the Gaussian level
        // above it, its local brightness, is still intact, and is fused right away.
        let levels = frame_levels
            .windows(2)
            .zip(self.fused.detail_levels())
            .zip(&self.guides);
        for ((pair, fused_level), guide) in levels {
            let (fine, coarse) = (pair[0], pair[1]);
            self.pass
                .encode_expand(gpu, encoder, coarse, fine, Combine::Subtract);
            let frame_level = FrameLevel {
                detail: fine,
                coarse,
                gain: self.gain.value(),
                guide,
                index,
            };
            match fused_level {
                FusedLevel::Soft(sums) => {
                    self.fusion
                        .encode_blend(gpu, encoder, frame_level, sums, self.soft_power);
                }
                FusedLevel::Picked { detail, strongest } => {
                    self.fusion
                        .encode_select(gpu, encoder, frame_level, detail, strongest);
                }
            }
        }
        let frame_top = FrameTop {
            top: frame_top,
            gain: self.gain.value(),
            guide: self
                .guides
                .last()
                .expect("a pyramid always has a top level"),
            index,
        };
        self.top_mean
            .encode_add(gpu, encoder, frame_top, self.fused.top());
    }

    /// Reads the latest frame's gain back, for the log. Blocks until the GPU is done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while reading back.
    pub(crate) fn last_gain(&self, gpu: &GpuContext) -> Result<f32, GpuError> {
        self.gain.read_back(gpu)
    }

    /// Rebuilds the image so far down to a level small enough to read back quickly,
    /// and reads it back in linear light. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while rendering or reading back.
    pub(crate) fn live_result(&self, gpu: &GpuContext) -> Result<LinearImage, GpuError> {
        // The frame pyramid's buffers are free between frames.
        let scratch = self.frame_pyramid.upper_levels();
        self.fused
            .live_result(gpu, &self.pass, &self.fusion, scratch)
    }

    /// Collapses the fused pyramid into the stacked image and copies it back to the
    /// CPU. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while collapsing or reading back.
    pub(crate) fn finish(self, gpu: &GpuContext) -> Result<LinearImage, GpuError> {
        self.fused
            .finish(gpu, &self.pass, &self.fusion, &self.range)
    }
}
