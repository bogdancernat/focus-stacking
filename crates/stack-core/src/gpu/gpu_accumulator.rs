//! Blending frames on the GPU: the GPU counterpart of the CPU's `Accumulator`.

use bytemuck::{Pod, Zeroable};
use wgpu::{Buffer, BufferDescriptor, BufferUsages, CommandEncoder, CommandEncoderDescriptor};

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;
use super::read_back::read_buffer;
use crate::raster::ImageSize;
use crate::stack::{AccumulateError, DepthMap, FocusSettings, StackOutput, WEIGHT_FLOOR};

/// Blends one frame into the sums. Matches the CPU's `Accumulator::add`.
const ACCUMULATE_SHADER: &str = include_str!("shaders/accumulate.wgsl");

/// Divides the sums into the stacked image. Matches the CPU's `Accumulator::finish`.
const NORMALIZE_SHADER: &str = include_str!("shaders/normalize.wgsl");

/// Bytes per pixel of the sharpest-frame map: one `u32`.
const BYTES_PER_INDEX: u64 = size_of::<u32>() as u64;

/// Matches `Params` in `accumulate.wgsl`, padded to 32 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct AccumulateParams {
    width: u32,
    height: u32,
    frame_index: u32,
    sharpness_power: f32,
    weight_floor: f32,
    _padding: [u32; 3],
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
    max_weight: GpuScalarImage,
    /// The index of the frame with the highest weight so far, one `u32` per pixel.
    sharpest: Buffer,
    /// One more than the highest frame index added, so every index in the depth map is below it.
    frame_count: u16,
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
        let sharpest = gpu.device().create_buffer(&BufferDescriptor {
            label: Some("sharpest frame"),
            size: gpu.storage_buffer_len(size, BYTES_PER_INDEX)?,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        Ok(Self {
            accumulate: ImageShader::new(gpu, "accumulate", ACCUMULATE_SHADER),
            normalize: ImageShader::new(gpu, "normalize", NORMALIZE_SHADER),
            sharpness_power: settings.clamped_sharpness_power(),
            weighted_sum: GpuImage::zeroed(gpu, size, "weighted sum")?,
            total_weight: GpuScalarImage::new(gpu, size, "total weight")?,
            max_weight: GpuScalarImage::new(gpu, size, "max weight")?,
            sharpest,
            frame_count: 0,
        })
    }

    /// Records blending `frame`, number `frame_index` in the stack, into the sums,
    /// weighting each pixel by its `sharpness` raised to the settings' power.
    ///
    /// Frames may come in any order: where two frames are equally sharp, the depth
    /// map keeps the lower index, as the CPU's `Accumulator` does.
    ///
    /// # Errors
    ///
    /// Returns [`AccumulateError`] when the frame's size differs from the stack's,
    /// or its index is beyond the most frames a stack can hold.
    ///
    /// # Panics
    ///
    /// Panics if `sharpness` differs in size from `frame`, which is a bug in the caller.
    pub(crate) fn encode_add(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame_index: usize,
        frame: &GpuImage,
        sharpness: &GpuScalarImage,
    ) -> Result<(), AccumulateError> {
        let size = self.weighted_sum.size();
        if frame.size() != size {
            return Err(AccumulateError::SizeMismatch {
                expected: size,
                actual: frame.size(),
            });
        }
        assert_eq!(
            sharpness.size(),
            size,
            "the sharpness map must match the frame size"
        );
        // Index u16::MAX is left out, so the frame count still fits in a u16.
        let Some(index) = u16::try_from(frame_index)
            .ok()
            .filter(|&index| index < u16::MAX)
        else {
            return Err(AccumulateError::TooManyFrames {
                max: usize::from(u16::MAX),
            });
        };

        let params = AccumulateParams {
            width: size.width,
            height: size.height,
            frame_index: u32::from(index),
            sharpness_power: self.sharpness_power,
            weight_floor: WEIGHT_FLOOR,
            _padding: [0; 3],
        };
        let buffers = [
            frame.buffer(),
            sharpness.buffer(),
            self.weighted_sum.buffer(),
            self.total_weight.buffer(),
            self.max_weight.buffer(),
            &self.sharpest,
        ];
        self.accumulate
            .encode(gpu, encoder, size, &params, &buffers);
        self.frame_count = self.frame_count.max(index + 1);
        Ok(())
    }

    /// The running sums: Σ weight × color, and Σ weight, per pixel.
    pub(crate) fn sums(&self) -> (&GpuImage, &GpuScalarImage) {
        (&self.weighted_sum, &self.total_weight)
    }

    /// Divides each pixel's color sum by its total weight and copies the stacked image
    /// and the depth map back to the CPU. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError::NoFrames`] if no frame was added, or another [`GpuError`]
    /// when the GPU fails while finishing or reading back.
    pub(crate) fn finish(self, gpu: &GpuContext) -> Result<StackOutput, GpuError> {
        if self.frame_count == 0 {
            return Err(GpuError::NoFrames);
        }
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

        let image = self.weighted_sum.read_back(gpu)?;
        let sharpest = read_buffer::<u32>(gpu, &self.sharpest)?
            .into_iter()
            // Every index is below `frame_count`, which is a `u16`.
            .map(|index| u16::try_from(index).unwrap_or(u16::MAX))
            .collect();
        let depth = DepthMap::new(size, usize::from(self.frame_count), sharpest);
        Ok(StackOutput { image, depth })
    }
}
