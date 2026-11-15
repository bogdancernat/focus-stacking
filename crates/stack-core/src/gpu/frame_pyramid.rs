//! One frame's Laplacian pyramid, rebuilt in the same buffers for every frame.

use std::iter;

use wgpu::CommandEncoder;

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::pyramid_pass::{Combine, PyramidPass};
use crate::raster::ImageSize;

/// The levels of a frame's Laplacian pyramid above the full-size one.
///
/// The full-size level is the frame's own buffer, overwritten in place with its finest
/// detail, so a 20 MP frame needs only a third of its size again for the rest.
/// Between frames, the buffers are free to use as scratch space.
pub(crate) struct FramePyramid {
    /// Levels 1 to the top: detail levels, then the top, a small blurred copy.
    upper: Vec<GpuImage>,
}

impl FramePyramid {
    /// Allocates the levels above the full-size one, for a pyramid of `level_sizes`.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when a level doesn't fit in a GPU buffer.
    pub(crate) fn new(gpu: &GpuContext, level_sizes: &[ImageSize]) -> Result<Self, GpuError> {
        let upper = level_sizes
            .iter()
            .skip(1)
            .map(|&size| GpuImage::zeroed(gpu, size, "frame pyramid level"))
            .collect::<Result<_, _>>()?;
        Ok(Self { upper })
    }

    /// Records building `frame`'s pyramid: `frame` becomes its finest detail level,
    /// and the levels above hold the coarser detail and the top.
    pub(crate) fn encode_build(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        pass: &PyramidPass,
        frame: &GpuImage,
    ) {
        // Reduce all the way up first: each detail level needs the Gaussian level
        // above it, so detail is taken from the bottom up, before that level changes.
        let levels: Vec<&GpuImage> = iter::once(frame).chain(&self.upper).collect();
        for pair in levels.windows(2) {
            pass.encode_reduce(gpu, encoder, pair[0], pair[1]);
        }
        for pair in levels.windows(2) {
            pass.encode_expand(gpu, encoder, pair[1], pair[0], Combine::Subtract);
        }
    }

    /// The levels above the full-size one, finest first. The last is the top.
    pub(crate) fn upper_levels(&self) -> &[GpuImage] {
        &self.upper
    }
}
