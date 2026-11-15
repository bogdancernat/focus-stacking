//! The GPU work for each frame: warp it onto the reference, measure its sharpness,
//! note it in the depth map and blend it in.

use wgpu::CommandEncoderDescriptor;

use super::blur_pass::BlurPass;
use super::depth_tracker::DepthTracker;
use super::gpu_accumulator::GpuAccumulator;
use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::laplacian_pass::LaplacianPass;
use super::live_result_pass::LiveResultPass;
use super::pyramid_fusion::PyramidFusion;
use super::warp_pass::WarpPass;
use crate::align::Homography;
use crate::grouping::Frame;
use crate::raster::{ImageSize, LinearImage, PreviewImage};
use crate::stack::{AccumulateError, BlendMethod, StackError, StackOutput, StackSettings};

/// The warp shader and its output, made for the first frame that is warped.
struct Warp {
    pass: WarpPass,
    /// The frame resampled onto the reference's pixel grid.
    warped: GpuImage,
}

/// How frames are blended, with the GPU state each method keeps.
enum Blend {
    WeightedAverage {
        accumulator: GpuAccumulator,
        /// Made for the first live result.
        live_result: Option<LiveResultPass>,
    },
    Pyramid(PyramidFusion),
}

/// The compiled shaders and GPU buffers for stacking frames of one size, reused for
/// every frame, however many there are. For a 20 MP stack: about 1 GB with the
/// weighted average, 1.3 GB with pyramid fusion, and 320 MB more when aligning.
pub(crate) struct GpuStacker {
    laplacian: LaplacianPass,
    blur: BlurPass,
    warp: Option<Warp>,
    frame: GpuImage,
    sharpness: GpuScalarImage,
    blur_scratch: GpuScalarImage,
    depth: DepthTracker,
    blend: Blend,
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
        let blend = match settings.blend {
            BlendMethod::WeightedAverage => Blend::WeightedAverage {
                accumulator: GpuAccumulator::new(gpu, size, &settings.focus)?,
                live_result: None,
            },
            BlendMethod::Pyramid => Blend::Pyramid(PyramidFusion::new(gpu, size)?),
        };
        Ok(Self {
            laplacian: LaplacianPass::new(gpu),
            blur: BlurPass::new(gpu, settings.focus.blur_sigma),
            warp: None,
            frame: GpuImage::zeroed(gpu, size, "frame")?,
            sharpness: GpuScalarImage::new(gpu, size, "sharpness")?,
            blur_scratch: GpuScalarImage::new(gpu, size, "blur scratch")?,
            depth: DepthTracker::new(gpu, size, &settings.focus)?,
            blend,
        })
    }

    /// Uploads `image`, frame `index` of the stack, and submits its GPU work as one
    /// batch: warping it onto the reference's grid when `reference_to_frame` is given,
    /// then measuring its sharpness, noting it in the depth map and blending it in.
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
        match &mut self.blend {
            Blend::WeightedAverage { accumulator, .. } => {
                accumulator.encode_add(gpu, &mut encoder, placed, &self.sharpness);
            }
            // Last, since it overwrites the frame with its finest detail.
            Blend::Pyramid(fusion) => fusion.encode_add(gpu, &mut encoder, placed),
        }
        gpu.queue().submit([encoder.finish()]);
        Ok(())
    }

    /// A downscaled copy of the blend so far, for watching it build up. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails, or the preview buffer doesn't fit.
    pub(crate) fn live_result(&mut self, gpu: &GpuContext) -> Result<PreviewImage, GpuError> {
        match &mut self.blend {
            Blend::WeightedAverage {
                accumulator,
                live_result,
            } => {
                let pass = match live_result {
                    Some(pass) => pass,
                    None => live_result.insert(LiveResultPass::new(gpu, self.frame.size())?),
                };
                let (weighted_sum, total_weight) = accumulator.sums();
                pass.render(gpu, weighted_sum, total_weight)
            }
            Blend::Pyramid(fusion) => fusion.live_result(gpu),
        }
    }

    /// Finishes the blend and reads the stacked image and depth map back. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when no frame was added, or the GPU fails.
    pub(crate) fn finish(self, gpu: &GpuContext) -> Result<StackOutput, GpuError> {
        let depth = self.depth.finish(gpu)?;
        let image = match self.blend {
            Blend::WeightedAverage { accumulator, .. } => accumulator.finish(gpu)?,
            Blend::Pyramid(fusion) => fusion.finish(gpu)?,
        };
        Ok(StackOutput { image, depth })
    }
}
