//! The GPU work for each frame: warp it onto the reference, measure its sharpness,
//! note it in the depth map and fuse it in.

use wgpu::CommandEncoderDescriptor;

use super::blur_pass::BlurPass;
use super::depth_tracker::DepthTracker;
use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::laplacian_pass::LaplacianPass;
use super::pyramid_fusion::PyramidFusion;
use super::warp_pass::WarpPass;
use crate::align::Homography;
use crate::grouping::Frame;
use crate::raster::{ImageSize, LinearImage, PreviewImage};
use crate::stack::{AccumulateError, StackError, StackOutput, StackSettings};

/// The warp shader and its output, made for the first frame that is warped.
struct Warp {
    pass: WarpPass,
    /// The frame resampled onto the reference's pixel grid.
    warped: GpuImage,
}

/// The compiled shaders and GPU buffers for stacking frames of one size, reused for
/// every frame, however many there are. For a 20 MP stack: about 1.4 GB, and 320 MB
/// more when aligning.
pub(crate) struct GpuStacker {
    laplacian: LaplacianPass,
    blur: BlurPass,
    warp: Option<Warp>,
    frame: GpuImage,
    sharpness: GpuScalarImage,
    blur_scratch: GpuScalarImage,
    depth: DepthTracker,
    fusion: PyramidFusion,
}

impl GpuStacker {
    /// Compiles the shaders and allocates the buffers for frames of `size`.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the buffers don't fit in GPU memory.
    pub(crate) fn new(
        gpu: &GpuContext,
        size: ImageSize,
        settings: &StackSettings,
    ) -> Result<Self, GpuError> {
        Ok(Self {
            laplacian: LaplacianPass::new(gpu),
            blur: BlurPass::new(gpu, settings.focus.blur_sigma),
            warp: None,
            frame: GpuImage::zeroed(gpu, size, "frame")?,
            sharpness: GpuScalarImage::new(gpu, size, "sharpness")?,
            blur_scratch: GpuScalarImage::new(gpu, size, "blur scratch")?,
            depth: DepthTracker::new(gpu, size, &settings.focus)?,
            fusion: PyramidFusion::new(gpu, size, settings.smoothing)?,
        })
    }

    /// Uploads `image`, frame `index` of the stack, and submits its GPU work as one
    /// batch: warping it onto the reference's grid when `reference_to_frame` is given,
    /// then measuring its sharpness, noting it in the depth map and fusing it in.
    /// Doesn't wait for the GPU.
    ///
    /// # Errors
    ///
    /// Returns [`StackError`] when the image's size differs from the stack's, the
    /// index is beyond what a stack can hold, or the warp buffer doesn't fit.
    pub(crate) fn add_frame(
        &mut self,
        gpu: &GpuContext,
        frame: &Frame,
        index: usize,
        image: &LinearImage,
        reference_to_frame: Option<&Homography>,
    ) -> Result<(), StackError> {
        let accumulate_error = |source| StackError::Accumulate {
            path: frame.path.clone(),
            source,
        };
        let expected = self.frame.size();
        if image.size() != expected {
            return Err(accumulate_error(AccumulateError::SizeMismatch {
                expected,
                actual: image.size(),
            }));
        }
        self.frame.write(gpu, image);

        let mut encoder = gpu
            .device()
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("stack frame"),
            });
        let placed = match reference_to_frame {
            Some(transform) => {
                let warp = match &mut self.warp {
                    Some(warp) => warp,
                    None => self.warp.insert(Warp {
                        pass: WarpPass::new(gpu),
                        warped: GpuImage::zeroed(gpu, expected, "warped frame")?,
                    }),
                };
                warp.pass
                    .encode(gpu, &mut encoder, &self.frame, transform, &warp.warped);
                &warp.warped
            }
            None => &self.frame,
        };
        self.laplacian
            .encode(gpu, &mut encoder, placed, &self.sharpness);
        self.blur
            .encode(gpu, &mut encoder, &self.sharpness, &self.blur_scratch);
        self.depth
            .encode_add(gpu, &mut encoder, index, &self.sharpness)
            .map_err(accumulate_error)?;
        // Last, since it overwrites the frame with its finest detail.
        self.fusion.encode_add(gpu, &mut encoder, placed);
        gpu.queue().submit([encoder.finish()]);
        Ok(())
    }

    /// The gain the latest frame was scaled by to match the reference's brightness,
    /// for the log. Blocks until the GPU is done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while reading back.
    pub(crate) fn last_gain(&self, gpu: &GpuContext) -> Result<f32, GpuError> {
        self.fusion.last_gain(gpu)
    }

    /// A downscaled copy of the fusion so far, for watching it build up. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails, or the preview buffer doesn't fit.
    pub(crate) fn live_result(&self, gpu: &GpuContext) -> Result<PreviewImage, GpuError> {
        self.fusion.live_result(gpu)
    }

    /// Finishes the blend and reads the stacked image and depth map back. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when no frame was added, or the GPU fails.
    pub(crate) fn finish(self, gpu: &GpuContext) -> Result<StackOutput, GpuError> {
        let depth = self.depth.finish(gpu)?;
        let image = self.fusion.finish(gpu)?;
        Ok(StackOutput { image, depth })
    }
}
