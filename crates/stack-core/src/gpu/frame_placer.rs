//! Uploads frames and resamples them onto the reference frame's pixel grid.

use wgpu::CommandEncoder;

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::warp_pass::WarpPass;
use crate::align::Homography;
use crate::grouping::Frame;
use crate::raster::{ImageSize, LinearImage};
use crate::stack::{AccumulateError, StackError};

/// The warp shader and its output, made for the first frame that is warped.
struct Warp {
    pass: WarpPass,
    /// The frame resampled onto the reference's pixel grid.
    warped: GpuImage,
}

/// The buffers one frame at a time passes through, reused for every frame. For a 20 MP
/// stack: 320 MB, and as much again when aligning.
pub(crate) struct FramePlacer {
    frame: GpuImage,
    warp: Option<Warp>,
}

impl FramePlacer {
    /// Allocates the buffer for frames of `size`.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when it doesn't fit in GPU memory.
    pub(crate) fn new(gpu: &GpuContext, size: ImageSize) -> Result<Self, GpuError> {
        Ok(Self {
            frame: GpuImage::zeroed(gpu, size, "frame")?,
            warp: None,
        })
    }

    /// The size every frame must have.
    pub(crate) fn size(&self) -> ImageSize {
        self.frame.size()
    }

    /// Uploads `image`, decoded from `frame`, and records warping it onto the
    /// reference's grid when `reference_to_frame` is given. Returns the placed frame,
    /// which the caller may overwrite.
    ///
    /// # Errors
    ///
    /// Returns [`StackError`] when the image's size differs from the stack's, or the
    /// warp buffer doesn't fit.
    pub(crate) fn encode_place(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame: &Frame,
        image: &LinearImage,
        reference_to_frame: Option<&Homography>,
    ) -> Result<&GpuImage, StackError> {
        let expected = self.size();
        if image.size() != expected {
            return Err(StackError::Accumulate {
                path: frame.path.clone(),
                source: AccumulateError::SizeMismatch {
                    expected,
                    actual: image.size(),
                },
            });
        }
        self.frame.write(gpu, image);
        let Some(transform) = reference_to_frame else {
            return Ok(&self.frame);
        };
        let warp = match self.warp.take() {
            Some(warp) => warp,
            None => Warp {
                pass: WarpPass::new(gpu),
                warped: GpuImage::zeroed(gpu, expected, "warped frame")?,
            },
        };
        let warp = self.warp.insert(warp);
        warp.pass
            .encode(gpu, encoder, &self.frame, transform, &warp.warped);
        Ok(&warp.warped)
    }
}
