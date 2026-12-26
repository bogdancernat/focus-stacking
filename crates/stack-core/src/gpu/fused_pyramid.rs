//! The stack's fused pyramid: per detail level, the detail fused so far and how strong
//! it is, the mean of the frames' tops, and collapsing it all back into an image.

use wgpu::CommandEncoderDescriptor;

use super::color_range::ColorRange;
use super::fusion_pass::{BlendSums, FusionPass};
use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::pyramid_levels::first_level_within;
use super::pyramid_pass::{Combine, PyramidPass};
use crate::raster::{ImageSize, LinearImage};

/// The live result's longer edge stays at most this long: enough to fill the
/// viewer, while reading it back each time takes milliseconds, not a full frame's 320 MB.
const LIVE_RESULT_MAX_EDGE: u32 = 2048;

/// How many of the finest detail levels are fused as a soft maximum. They hold nearly
/// all of a sensor's pixel-level noise. Coarser levels keep the hard pick, so blurred
/// frames don't soften them.
const SOFT_LEVELS: usize = 2;

/// One detail level of the fused pyramid, as it takes in a frame's detail.
pub(crate) enum FusedLevel<'a> {
    /// One of the finest levels, fused as a soft maximum into running sums.
    Soft(BlendSums<'a>),
    /// A coarser level, holding the strongest frame's detail.
    Picked {
        detail: &'a GpuImage,
        strongest: &'a GpuScalarImage,
    },
}

/// The fused pyramid, in GPU memory.
pub(crate) struct FusedPyramid {
    /// Detail levels, finest first, then the mean of the frames' tops. The soft levels
    /// hold weighted sums until they are divided by their weights.
    levels: Vec<GpuImage>,
    /// Per detail level, the strongest detail fused so far at each pixel.
    strongest: Vec<GpuScalarImage>,
    /// Per soft level, the total weight of the frames blended in at each pixel.
    weights: Vec<GpuScalarImage>,
    /// The level the live result is rebuilt down to: small enough to read back quickly.
    live_level: usize,
}

impl FusedPyramid {
    /// Allocates an empty pyramid with levels of `sizes`, full size first.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when a level doesn't fit in a GPU buffer.
    pub(crate) fn new(gpu: &GpuContext, sizes: &[ImageSize]) -> Result<Self, GpuError> {
        let levels = sizes
            .iter()
            .map(|&size| GpuImage::zeroed(gpu, size, "fused pyramid level"))
            .collect::<Result<_, _>>()?;
        let detail_sizes = &sizes[..sizes.len().saturating_sub(1)];
        let strongest = detail_sizes
            .iter()
            .map(|&size| GpuScalarImage::new(gpu, size, "strongest detail"))
            .collect::<Result<_, _>>()?;
        let weights = detail_sizes
            .iter()
            .take(SOFT_LEVELS)
            .map(|&size| GpuScalarImage::new(gpu, size, "soft level weights"))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            levels,
            strongest,
            weights,
            live_level: first_level_within(sizes, LIVE_RESULT_MAX_EDGE),
        })
    }

    /// The detail levels, finest first.
    pub(crate) fn detail_levels(&self) -> impl Iterator<Item = FusedLevel<'_>> {
        let levels = self.levels.iter().zip(&self.strongest).enumerate();
        levels.map(
            |(level, (detail, strongest))| match self.weights.get(level) {
                Some(total_weight) => FusedLevel::Soft(BlendSums {
                    weighted_sum: detail,
                    total_weight,
                    strongest,
                }),
                None => FusedLevel::Picked { detail, strongest },
            },
        )
    }

    /// The mean of the frames' tops.
    pub(crate) fn top(&self) -> &GpuImage {
        self.levels
            .last()
            .expect("a pyramid always has a top level")
    }

    /// Rebuilds the image so far down to a level small enough to read back quickly,
    /// in `scratch`, a frame pyramid's levels above full size, and reads it back in
    /// linear light. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while rendering or reading back.
    pub(crate) fn live_result(
        &self,
        gpu: &GpuContext,
        pass: &PyramidPass,
        fusion: &FusionPass,
        scratch: &[GpuImage],
    ) -> Result<LinearImage, GpuError> {
        // Level k's scratch buffer sits at k - 1.
        let top = self.levels.len() - 1;
        let mut encoder = gpu
            .device()
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("pyramid live result"),
            });
        self.levels[top].encode_copy_to(&mut encoder, &scratch[top - 1]);
        for level in (self.live_level..top).rev() {
            let (rebuilt_above, target) = (&scratch[level], &scratch[level - 1]);
            self.levels[level].encode_copy_to(&mut encoder, target);
            if let Some(total_weight) = self.weights.get(level) {
                fusion.encode_divide(gpu, &mut encoder, target, total_weight);
            }
            pass.encode_expand(gpu, &mut encoder, rebuilt_above, target, Combine::Add);
        }
        gpu.queue().submit([encoder.finish()]);
        scratch[self.live_level - 1].read_back(gpu)
    }

    /// Collapses the pyramid into the stacked image, clamps it to `range` and copies it
    /// back to the CPU.
    /// Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while collapsing or reading back.
    pub(crate) fn finish(
        self,
        gpu: &GpuContext,
        pass: &PyramidPass,
        fusion: &FusionPass,
        range: &ColorRange,
    ) -> Result<LinearImage, GpuError> {
        let mut encoder = gpu
            .device()
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("collapse pyramid"),
            });
        for (weighted_sum, total_weight) in self.levels.iter().zip(&self.weights) {
            fusion.encode_divide(gpu, &mut encoder, weighted_sum, total_weight);
        }
        // From the top down: each level gains the expanded, already rebuilt level above.
        for pair in self.levels.windows(2).rev() {
            pass.encode_expand(gpu, &mut encoder, &pair[1], &pair[0], Combine::Add);
        }
        range.encode_clamp(gpu, &mut encoder, &self.levels[0]);
        gpu.queue().submit([encoder.finish()]);
        self.levels[0].read_back(gpu)
    }
}
