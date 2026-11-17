//! One frame's Laplacian pyramid, rebuilt in the same buffers for every frame.

use wgpu::CommandEncoder;

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::pyramid_pass::PyramidPass;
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

    /// Records reducing `frame` all the way up: the levels above it become its
    /// Gaussian pyramid, up to the top. Turning them into detail is up to the caller,
    /// from the bottom up, since each detail level needs the Gaussian level above it.
    pub(crate) fn encode_reduce(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        pass: &PyramidPass,
        frame: &GpuImage,
    ) {
        let mut finer = frame;
        for coarser in &self.upper {
            pass.encode_reduce(gpu, encoder, finer, coarser);
            finer = coarser;
        }
    }

    /// The levels above the full-size one, finest first. The last is the top.
    pub(crate) fn upper_levels(&self) -> &[GpuImage] {
        &self.upper
    }
}
