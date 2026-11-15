//! The GPU work for each frame: warp it onto the reference, measure its sharpness, blend it in.

use wgpu::CommandEncoderDescriptor;

use super::blur_pass::BlurPass;
use super::gpu_accumulator::GpuAccumulator;
use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::laplacian_pass::LaplacianPass;
use super::live_result_pass::LiveResultPass;
use super::warp_pass::WarpPass;
use crate::align::Homography;
use crate::grouping::Frame;
use crate::raster::{ImageSize, LinearImage, PreviewImage};
use crate::stack::{AccumulateError, FocusSettings, StackError, StackOutput};

/// The warp shader and its output, made for the first frame that is warped.
struct Warp {
    pass: WarpPass,
    /// The frame resampled onto the reference's pixel grid.
    warped: GpuImage,
}

/// The compiled shaders and GPU buffers for stacking frames of one size, reused for
/// every frame: about 1 GB for a 20 MP stack, 1.3 GB when aligning, however many frames.
pub(crate) struct GpuStacker {
    laplacian: LaplacianPass,
    blur: BlurPass,
    warp: Option<Warp>,
    /// Made for the first live result.
    live_result: Option<LiveResultPass>,
    frame: GpuImage,
    sharpness: GpuScalarImage,
    blur_scratch: GpuScalarImage,
    accumulator: GpuAccumulator,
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
        settings: &FocusSettings,
    ) -> Result<Self, GpuError> {
        Ok(Self {
            laplacian: LaplacianPass::new(gpu),
            blur: BlurPass::new(gpu, settings.blur_sigma),
            warp: None,
            live_result: None,
            frame: GpuImage::zeroed(gpu, size, "frame")?,
            sharpness: GpuScalarImage::new(gpu, size, "sharpness")?,
            blur_scratch: GpuScalarImage::new(gpu, size, "blur scratch")?,
            accumulator: GpuAccumulator::new(gpu, size, settings)?,
        })
    }

    /// Uploads `image`, frame `index` of the stack, and submits its GPU work as one
    /// batch: warping it onto the reference's grid when `reference_to_frame` is given,
    /// then measuring its sharpness and blending it in. Doesn't wait for the GPU.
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
        self.accumulator
            .encode_add(gpu, &mut encoder, index, placed, &self.sharpness)
            .map_err(accumulate_error)?;
        gpu.queue().submit([encoder.finish()]);
        Ok(())
    }

    /// A downscaled copy of the blend so far, for watching it build up. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails, or the preview buffer doesn't fit.
    pub(crate) fn live_result(&mut self, gpu: &GpuContext) -> Result<PreviewImage, GpuError> {
        let pass = match &mut self.live_result {
            Some(pass) => pass,
            None => self
                .live_result
                .insert(LiveResultPass::new(gpu, self.frame.size())?),
        };
        let (weighted_sum, total_weight) = self.accumulator.sums();
        pass.render(gpu, weighted_sum, total_weight)
    }

    /// Finishes the blend and reads the stacked image and depth map back. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when no frame was added, or the GPU fails.
    pub(crate) fn finish(self, gpu: &GpuContext) -> Result<StackOutput, GpuError> {
        self.accumulator.finish(gpu)
    }
}
