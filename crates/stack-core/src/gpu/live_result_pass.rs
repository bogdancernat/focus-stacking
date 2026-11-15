//! A small, normalized copy of the running blend, for watching a stack build up.

use bytemuck::{Pod, Zeroable};
use wgpu::CommandEncoderDescriptor;

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;
use crate::raster::{ImageSize, PreviewImage};

/// Averages blocks of the blend's sums into a preview. See the shader for details.
const SHADER: &str = include_str!("shaders/live_result.wgsl");

/// The live result's longer edge stays at most this long: enough to fill the
/// viewer, while reading it back each time takes milliseconds, not a full frame's 320 MB.
pub(crate) const LIVE_RESULT_MAX_EDGE: u32 = 2048;

/// Matches `Params` in `live_result.wgsl`: 16 bytes, already uniform-aligned.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct LiveResultParams {
    width: u32,
    height: u32,
    source_width: u32,
    factor: u32,
}

/// Renders downscaled previews of a running blend.
pub(crate) struct LiveResultPass {
    shader: ImageShader,
    params: LiveResultParams,
    preview: GpuImage,
}

impl LiveResultPass {
    /// Compiles the shader and allocates the preview for sums of `source` size.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the preview buffer cannot be created.
    pub(crate) fn new(gpu: &GpuContext, source: ImageSize) -> Result<Self, GpuError> {
        let factor = source
            .width
            .max(source.height)
            .div_ceil(LIVE_RESULT_MAX_EDGE)
            .max(1);
        let size = ImageSize::new(source.width / factor, source.height / factor);
        Ok(Self {
            shader: ImageShader::new(gpu, "live result", SHADER),
            params: LiveResultParams {
                width: size.width,
                height: size.height,
                source_width: source.width,
                factor,
            },
            preview: GpuImage::zeroed(gpu, size, "live result")?,
        })
    }

    /// Renders the blend from its sums, normalized and downscaled, and reads it back
    /// as an sRGB preview. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while rendering or reading back.
    pub(crate) fn render(
        &self,
        gpu: &GpuContext,
        weighted_sum: &GpuImage,
        total_weight: &GpuScalarImage,
    ) -> Result<PreviewImage, GpuError> {
        let mut encoder = gpu
            .device()
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("live result"),
            });
        let buffers = [
            weighted_sum.buffer(),
            total_weight.buffer(),
            self.preview.buffer(),
        ];
        self.shader.encode(
            gpu,
            &mut encoder,
            self.preview.size(),
            &self.params,
            &buffers,
        );
        gpu.queue().submit([encoder.finish()]);
        let linear = self.preview.read_back(gpu)?;
        Ok(PreviewImage::from_linear(&linear))
    }
}
