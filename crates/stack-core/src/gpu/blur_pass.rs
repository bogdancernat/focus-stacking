//! The GPU's second focus-measure step: a separable Gaussian blur of the sharpness map.

use bytemuck::{Pod, Zeroable};
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{Buffer, BufferUsages, CommandEncoder};

use super::gpu_context::GpuContext;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;
use crate::stack::GaussianKernel;

/// The shader, matching the CPU reference's row and column blurs.
const SHADER: &str = include_str!("shaders/gaussian_blur.wgsl");

/// The direction one blur dispatch runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Axis {
    Rows,
    Columns,
}

impl Axis {
    /// The value of `Params.axis` in `gaussian_blur.wgsl`.
    fn shader_value(self) -> u32 {
        match self {
            Self::Rows => 0,
            Self::Columns => 1,
        }
    }
}

/// Image dimensions and blur direction for the shader. Matches `Params` in
/// `gaussian_blur.wgsl`, 16 bytes as uniform buffers require.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct BlurParams {
    width: u32,
    height: u32,
    axis: u32,
    _padding: u32,
}

/// Blurs single-channel images on the GPU with a separable Gaussian.
///
/// Create it once per stack; the compiled shader and kernel are reused for every frame.
pub(crate) struct BlurPass {
    shader: ImageShader,
    /// The kernel's weights, computed exactly as the CPU reference does.
    weights: Buffer,
}

impl BlurPass {
    /// Compiles the shader and uploads the weights of a Gaussian with standard deviation
    /// `sigma` pixels. A `sigma` of zero, below zero, or NaN leaves maps unchanged.
    pub(crate) fn new(gpu: &GpuContext, sigma: f32) -> Self {
        let kernel = GaussianKernel::new(sigma);
        let weights = gpu.device().create_buffer_init(&BufferInitDescriptor {
            label: Some("gaussian weights"),
            contents: bytemuck::cast_slice(kernel.weights()),
            usage: BufferUsages::STORAGE,
        });
        Self {
            shader: ImageShader::new(gpu, "gaussian blur", SHADER),
            weights,
        }
    }

    /// Records the blur into `encoder`: `map` is blurred along rows into `scratch`,
    /// then along columns back into `map`.
    ///
    /// # Panics
    ///
    /// Panics if `map` and `scratch` differ in size, which is a bug in the caller.
    pub(crate) fn encode(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        map: &GpuScalarImage,
        scratch: &GpuScalarImage,
    ) {
        assert_eq!(
            map.size(),
            scratch.size(),
            "the blur's scratch map must match the map's size"
        );
        self.encode_axis(gpu, encoder, Axis::Rows, map, scratch);
        self.encode_axis(gpu, encoder, Axis::Columns, scratch, map);
    }

    fn encode_axis(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        axis: Axis,
        source: &GpuScalarImage,
        blurred: &GpuScalarImage,
    ) {
        let size = source.size();
        let params = BlurParams {
            width: size.width,
            height: size.height,
            axis: axis.shader_value(),
            _padding: 0,
        };
        let buffers = [&self.weights, source.buffer(), blurred.buffer()];
        self.shader.encode(gpu, encoder, size, &params, &buffers);
    }
}
