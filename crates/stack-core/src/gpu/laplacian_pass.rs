//! The GPU's first focus-measure step: luminance, then the absolute Laplacian.

use bytemuck::{Pod, Zeroable};
use wgpu::CommandEncoder;

use super::gpu_context::GpuContext;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;

/// The shader, matching the CPU reference's luminance and Laplacian.
const SHADER: &str = include_str!("shaders/laplacian.wgsl");

/// Image dimensions for the shader. Matches `Params` in `laplacian.wgsl`,
/// padded to 16 bytes as uniform buffers require.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct LaplacianParams {
    width: u32,
    height: u32,
    _padding: [u32; 2],
}

/// Computes each pixel's unblurred sharpness on the GPU: the absolute Laplacian of its luminance.
///
/// Create it once; the compiled shader is reused for every frame.
pub(crate) struct LaplacianPass {
    shader: ImageShader,
}

impl LaplacianPass {
    /// Compiles the shader.
    pub(crate) fn new(gpu: &GpuContext) -> Self {
        Self {
            shader: ImageShader::new(gpu, "laplacian", SHADER),
        }
    }

    /// Records the pass into `encoder`: reads `image`, writes `sharpness`.
    ///
    /// # Panics
    ///
    /// Panics if `image` and `sharpness` differ in size, which is a bug in the caller.
    pub(crate) fn encode(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        image: &GpuImage,
        sharpness: &GpuScalarImage,
    ) {
        let size = image.size();
        assert_eq!(
            size,
            sharpness.size(),
            "the sharpness map must match the image size"
        );
        let params = LaplacianParams {
            width: size.width,
            height: size.height,
            _padding: [0; 2],
        };
        let buffers = [image.buffer(), sharpness.buffer()];
        self.shader.encode(gpu, encoder, size, &params, &buffers);
    }
}
