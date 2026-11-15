//! Weighted-average blending on the GPU: the blending half of the CPU's `Accumulator`.

use bytemuck::{Pod, Zeroable};
use wgpu::{CommandEncoder, CommandEncoderDescriptor};

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;
use crate::raster::{ImageSize, LinearImage};
use crate::stack::{FocusSettings, WEIGHT_FLOOR};

/// Blends one frame into the sums. Matches the CPU's `Accumulator::add`.
const ACCUMULATE_SHADER: &str = include_str!("shaders/accumulate.wgsl");

/// Divides the sums into the stacked image. Matches the CPU's `Accumulator::finish`.
const NORMALIZE_SHADER: &str = include_str!("shaders/normalize.wgsl");

/// Matches `Params` in `accumulate.wgsl`: 16 bytes, already uniform-aligned.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct AccumulateParams {
    width: u32,
    height: u32,
    sharpness_power: f32,
    weight_floor: f32,
}

/// Matches `Params` in `normalize.wgsl`, padded to 16 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct NormalizeParams {
    width: u32,
    height: u32,
    _padding: [u32; 2],
}

/// Blends frames one at a time on the GPU into a sharpness-weighted average,
/// keeping only running sums in GPU memory, like the CPU's `Accumulator`.
pub(crate) struct GpuAccumulator {
    accumulate: ImageShader,
    normalize: ImageShader,
    sharpness_power: f32,
    /// Σ weight × color per pixel; normalized in place by [`GpuAccumulator::finish`].
    weighted_sum: GpuImage,
    total_weight: GpuScalarImage,
}

impl GpuAccumulator {
    /// Compiles the shaders and allocates zeroed sums for frames of `size`.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the sums don't fit in GPU buffers.
    pub(crate) fn new(
        gpu: &GpuContext,
        size: ImageSize,
        settings: &FocusSettings,
    ) -> Result<Self, GpuError> {
        Ok(Self {
            accumulate: ImageShader::new(gpu, "accumulate", ACCUMULATE_SHADER),
            normalize: ImageShader::new(gpu, "normalize", NORMALIZE_SHADER),
            sharpness_power: settings.clamped_sharpness_power(),
            weighted_sum: GpuImage::zeroed(gpu, size, "weighted sum")?,
            total_weight: GpuScalarImage::new(gpu, size, "total weight")?,
        })
    }

    /// Records blending `frame` into the sums, weighting each pixel by its `sharpness`
    /// raised to the settings' power. Frames may come in any order.
    ///
    /// # Panics
    ///
    /// Panics if `frame` or `sharpness` differs in size from the sums, which is a bug
    /// in the caller.
    pub(crate) fn encode_add(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame: &GpuImage,
        sharpness: &GpuScalarImage,
    ) {
        let size = self.weighted_sum.size();
        assert_eq!(frame.size(), size, "the frame must match the sums' size");
        assert_eq!(
            sharpness.size(),
            size,
            "the sharpness map must match the sums' size"
        );
        let params = AccumulateParams {
            width: size.width,
            height: size.height,
            sharpness_power: self.sharpness_power,
            weight_floor: WEIGHT_FLOOR,
        };
        let buffers = [
            frame.buffer(),
            sharpness.buffer(),
            self.weighted_sum.buffer(),
            self.total_weight.buffer(),
        ];
        self.accumulate
            .encode(gpu, encoder, size, &params, &buffers);
    }

    /// The running sums: Σ weight × color, and Σ weight, per pixel.
    pub(crate) fn sums(&self) -> (&GpuImage, &GpuScalarImage) {
        (&self.weighted_sum, &self.total_weight)
    }

    /// Divides each pixel's color sum by its total weight and copies the stacked image
    /// back to the CPU. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while finishing or reading back.
    pub(crate) fn finish(self, gpu: &GpuContext) -> Result<LinearImage, GpuError> {
        let size = self.weighted_sum.size();
        let mut encoder = gpu
            .device()
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("normalize"),
            });
        let params = NormalizeParams {
            width: size.width,
            height: size.height,
            _padding: [0; 2],
        };
        let buffers = [self.weighted_sum.buffer(), self.total_weight.buffer()];
        self.normalize
            .encode(gpu, &mut encoder, size, &params, &buffers);
        gpu.queue().submit([encoder.finish()]);
        self.weighted_sum.read_back(gpu)
    }
}
