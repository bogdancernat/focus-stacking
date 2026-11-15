//! One `f32` per pixel in GPU memory, such as a sharpness map.

use std::fmt;

use wgpu::{Buffer, BufferDescriptor, BufferUsages};

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use crate::raster::ImageSize;

/// Bytes per pixel: one `f32`.
const BYTES_PER_PIXEL: u64 = size_of::<f32>() as u64;

/// A single-channel `f32` image in a GPU storage buffer, row by row from the top-left,
/// so shaders can read it as `array<f32>`. It starts at zero: wgpu zero-fills new buffers.
pub(crate) struct GpuScalarImage {
    size: ImageSize,
    buffer: Buffer,
}

impl GpuScalarImage {
    /// Allocates an image of `size` on the GPU. Allocate once and reuse it for every frame.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError::TooLarge`] or [`GpuError::Empty`] when `size` cannot be stored.
    pub(crate) fn new(gpu: &GpuContext, size: ImageSize, label: &str) -> Result<Self, GpuError> {
        let buffer = gpu.device().create_buffer(&BufferDescriptor {
            label: Some(label),
            size: gpu.storage_buffer_len(size, BYTES_PER_PIXEL)?,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        Ok(Self { size, buffer })
    }

    /// Width and height in pixels.
    pub(crate) fn size(&self) -> ImageSize {
        self.size
    }

    /// The storage buffer, for binding to a shader.
    pub(crate) fn buffer(&self) -> &Buffer {
        &self.buffer
    }
}

// Hand-written to match the other image types, which never print pixel data.
impl fmt::Debug for GpuScalarImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GpuScalarImage")
            .field("size", &self.size)
            .field("format", &"f32, GPU storage buffer")
            .finish_non_exhaustive()
    }
}
