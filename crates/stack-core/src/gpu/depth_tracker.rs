//! The depth map on the GPU: which frame is sharpest at each pixel.

use bytemuck::{Pod, Zeroable};
use wgpu::{Buffer, BufferDescriptor, BufferUsages, CommandEncoder};

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;
use super::read_back::read_buffer;
use crate::raster::ImageSize;
use crate::stack::{AccumulateError, DepthMap, FocusSettings, WEIGHT_FLOOR};

/// Keeps the sharpest frame per pixel. Matches the depth half of the CPU's `Accumulator::add`.
const SHADER: &str = include_str!("shaders/track_sharpest.wgsl");

/// Bytes per pixel of the sharpest-frame map: one `u32`.
const BYTES_PER_INDEX: u64 = size_of::<u32>() as u64;

/// Matches `Params` in `track_sharpest.wgsl`, padded to 32 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct TrackParams {
    width: u32,
    height: u32,
    frame_index: u32,
    sharpness_power: f32,
    weight_floor: f32,
    _padding: [u32; 3],
}

/// Tracks the sharpest frame at each pixel as frames arrive, for the depth map.
pub(crate) struct DepthTracker {
    shader: ImageShader,
    sharpness_power: f32,
    max_weight: GpuScalarImage,
    /// The index of the frame with the highest weight so far, one `u32` per pixel.
    sharpest: Buffer,
    /// One more than the highest frame index added, so every index in the depth map is below it.
    frame_count: u16,
}

impl DepthTracker {
    /// Compiles the shader and allocates the maps for frames of `size`.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the maps don't fit in GPU buffers.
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
            shader: ImageShader::new(gpu, "track sharpest", SHADER),
            sharpness_power: settings.clamped_sharpness_power(),
            max_weight: GpuScalarImage::new(gpu, size, "max weight")?,
            sharpest,
            frame_count: 0,
        })
    }

    /// Records comparing frame `frame_index`'s `sharpness` with the sharpest so far.
    /// Where two frames are equally sharp, the lower index stays, as on the CPU.
    /// Returns the index as the depth map stores it.
    ///
    /// # Errors
    ///
    /// Returns [`AccumulateError::TooManyFrames`] when the index is beyond the most
    /// frames a stack can hold.
    ///
    /// # Panics
    ///
    /// Panics if `sharpness` differs in size from the maps, which is a bug in the caller.
    pub(crate) fn encode_add(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame_index: usize,
        sharpness: &GpuScalarImage,
    ) -> Result<u16, AccumulateError> {
        let size = self.max_weight.size();
        assert_eq!(
            sharpness.size(),
            size,
            "the sharpness map must match the depth map's size"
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
        let params = TrackParams {
            width: size.width,
            height: size.height,
            frame_index: u32::from(index),
            sharpness_power: self.sharpness_power,
            weight_floor: WEIGHT_FLOOR,
            _padding: [0; 3],
        };
        let buffers = [sharpness.buffer(), self.max_weight.buffer(), &self.sharpest];
        self.shader.encode(gpu, encoder, size, &params, &buffers);
        self.frame_count = self.frame_count.max(index + 1);
        Ok(index)
    }

    /// Copies the depth map back to the CPU, after all work submitted so far. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError::NoFrames`] if no frame was added, or another [`GpuError`]
    /// when the GPU fails while reading back.
    pub(crate) fn finish(self, gpu: &GpuContext) -> Result<DepthMap, GpuError> {
        if self.frame_count == 0 {
            return Err(GpuError::NoFrames);
        }
        let sharpest = read_buffer::<u32>(gpu, &self.sharpest)?
            .into_iter()
            // Every index is below `frame_count`, which is a `u16`.
            .map(|index| u16::try_from(index).unwrap_or(u16::MAX))
            .collect();
        let size = self.max_weight.size();
        Ok(DepthMap::new(size, usize::from(self.frame_count), sharpest))
    }
}
