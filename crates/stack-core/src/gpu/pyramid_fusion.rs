//! Pyramid fusion on the GPU: for each band of detail and each pixel, the frame with
//! the strongest detail there.
//!
//! Each frame is split into a Laplacian pyramid: bands of detail from fine to coarse,
//! plus a small blurred top. In every band, each pixel keeps the detail of whichever
//! frame has the most around it, and the tops are averaged. Collapsing the fused pyramid
//! gives the stacked image (Burt and Kolczynski, 1993). A blurred frame's soft edge only
//! carries coarse detail, where the sharp frame's edge is as strong, so unlike in a
//! weighted average it cannot spread around the edge as a halo.

use std::iter;

use wgpu::{CommandEncoder, CommandEncoderDescriptor};

use super::frame_pyramid::FramePyramid;
use super::fusion_pass::FusionPass;
use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::live_result_pass::LIVE_RESULT_MAX_EDGE;
use super::pyramid_levels::{first_level_within, pyramid_level_sizes};
use super::pyramid_pass::{Combine, PyramidPass};
use crate::raster::{ImageSize, LinearImage, PreviewImage};

/// Fuses frames one at a time into a Laplacian pyramid on the GPU.
pub(crate) struct PyramidFusion {
    pass: PyramidPass,
    fusion: FusionPass,
    frame_pyramid: FramePyramid,
    /// The fused pyramid: detail levels, finest first, then the mean of the frames' tops.
    fused: Vec<GpuImage>,
    /// Per detail level, the strongest detail fused so far at each pixel.
    strongest: Vec<GpuScalarImage>,
    /// The level the live result is rebuilt down to: small enough to read back quickly.
    live_level: usize,
    frame_count: u32,
}

impl PyramidFusion {
    /// Compiles the shaders and allocates the pyramids for frames of `size`: about
    /// twice a frame's size, 640 MB for 20 MP.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when a level doesn't fit in a GPU buffer.
    pub(crate) fn new(gpu: &GpuContext, size: ImageSize) -> Result<Self, GpuError> {
        let sizes = pyramid_level_sizes(size);
        let fused = sizes
            .iter()
            .map(|&size| GpuImage::zeroed(gpu, size, "fused pyramid level"))
            .collect::<Result<_, _>>()?;
        let detail_sizes = &sizes[..sizes.len() - 1];
        let strongest = detail_sizes
            .iter()
            .map(|&size| GpuScalarImage::new(gpu, size, "strongest detail"))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            pass: PyramidPass::new(gpu),
            fusion: FusionPass::new(gpu),
            frame_pyramid: FramePyramid::new(gpu, &sizes)?,
            fused,
            strongest,
            live_level: first_level_within(&sizes, LIVE_RESULT_MAX_EDGE),
            frame_count: 0,
        })
    }

    /// Records fusing `frame` in. `frame` is overwritten with its finest detail.
    ///
    /// # Panics
    ///
    /// Panics if `frame` differs in size from the pyramid, which is a bug in the caller.
    pub(crate) fn encode_add(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame: &GpuImage,
    ) {
        let size = self.fused[0].size();
        assert_eq!(
            frame.size(),
            size,
            "the frame must match the pyramid's size"
        );
        self.frame_count += 1;
        self.frame_pyramid
            .encode_build(gpu, encoder, &self.pass, frame);

        let frame_levels: Vec<&GpuImage> = iter::once(frame)
            .chain(self.frame_pyramid.upper_levels())
            .collect();
        let (frame_top, frame_details) = frame_levels
            .split_last()
            .expect("a pyramid always has a top level");
        let (fused_top, fused_details) = self
            .fused
            .split_last()
            .expect("a pyramid always has a top level");
        let details = frame_details.iter().zip(fused_details).zip(&self.strongest);
        for ((frame_level, fused_level), strongest) in details {
            self.fusion
                .encode_select(gpu, encoder, frame_level, fused_level, strongest);
        }
        self.fusion
            .encode_mean(gpu, encoder, frame_top, fused_top, self.frame_count);
    }

    /// Rebuilds the image so far down to a level small enough to read back quickly,
    /// and reads it back as a preview. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while rendering or reading back.
    pub(crate) fn live_result(&self, gpu: &GpuContext) -> Result<PreviewImage, GpuError> {
        // The frame pyramid's buffers are free between frames. Level k's sits at k - 1.
        let scratch = self.frame_pyramid.upper_levels();
        let top = self.fused.len() - 1;
        let mut encoder = gpu
            .device()
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("pyramid live result"),
            });
        self.fused[top].encode_copy_to(&mut encoder, &scratch[top - 1]);
        for level in (self.live_level..top).rev() {
            let (rebuilt_above, target) = (&scratch[level], &scratch[level - 1]);
            self.fused[level].encode_copy_to(&mut encoder, target);
            self.pass
                .encode_expand(gpu, &mut encoder, rebuilt_above, target, Combine::Add);
        }
        gpu.queue().submit([encoder.finish()]);
        let linear = scratch[self.live_level - 1].read_back(gpu)?;
        Ok(PreviewImage::from_linear(&linear))
    }

    /// Collapses the fused pyramid into the stacked image and copies it back to the
    /// CPU. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while collapsing or reading back.
    pub(crate) fn finish(self, gpu: &GpuContext) -> Result<LinearImage, GpuError> {
        let mut encoder = gpu
            .device()
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("collapse pyramid"),
            });
        // From the top down: each level gains the expanded, already rebuilt level above.
        for pair in self.fused.windows(2).rev() {
            self.pass
                .encode_expand(gpu, &mut encoder, &pair[1], &pair[0], Combine::Add);
        }
        gpu.queue().submit([encoder.finish()]);
        self.fused[0].read_back(gpu)
    }
}
