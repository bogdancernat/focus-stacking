//! A linear image in GPU memory, and copying images between the CPU and the GPU.

use std::fmt;

use wgpu::{Buffer, BufferDescriptor, BufferUsages, CommandEncoder};

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::read_back::read_buffer;
use crate::raster::{ImageSize, LinearImage};

/// Bytes per pixel: four `f32` values, red, green, blue and alpha.
const BYTES_PER_PIXEL: u64 = (LinearImage::CHANNELS * size_of::<f32>()) as u64;

/// A linear RGBA image in a GPU storage buffer.
///
/// The layout matches [`LinearImage::pixels`]: one `vec4<f32>` per pixel, row by row
/// from the top-left, so shaders can read it as `array<vec4<f32>>`.
pub struct GpuImage {
    size: ImageSize,
    buffer: Buffer,
}

impl GpuImage {
    /// Copies `image` into a new GPU buffer.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError::TooLarge`] when the image doesn't fit in one GPU buffer,
    /// and [`GpuError::Empty`] when it has no pixels.
    pub fn upload(gpu: &GpuContext, image: &LinearImage) -> Result<Self, GpuError> {
        let gpu_image = Self::zeroed(gpu, image.size(), "linear image")?;
        gpu_image.write(gpu, image);
        Ok(gpu_image)
    }

    /// Replaces the contents with `image`, reusing the buffer. The copy happens
    /// before the next submitted work runs.
    ///
    /// # Panics
    ///
    /// Panics if `image` differs in size, which is a bug in the caller.
    pub(crate) fn write(&self, gpu: &GpuContext, image: &LinearImage) {
        assert_eq!(image.size(), self.size, "a GPU image keeps its size");
        gpu.queue()
            .write_buffer(&self.buffer, 0, bytemuck::cast_slice(image.pixels()));
    }

    /// Allocates an image of `size` with every value 0.0, e.g. for accumulators.
    /// wgpu zero-fills every new buffer.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError::TooLarge`] or [`GpuError::Empty`] when `size` cannot be stored.
    pub(crate) fn zeroed(gpu: &GpuContext, size: ImageSize, label: &str) -> Result<Self, GpuError> {
        let buffer = gpu.device().create_buffer(&BufferDescriptor {
            label: Some(label),
            size: gpu.storage_buffer_len(size, BYTES_PER_PIXEL)?,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Ok(Self { size, buffer })
    }

    /// Width and height in pixels.
    pub fn size(&self) -> ImageSize {
        self.size
    }

    /// The storage buffer, for binding to a shader.
    pub(crate) fn buffer(&self) -> &Buffer {
        &self.buffer
    }

    /// Records copying this image into `target`.
    ///
    /// # Panics
    ///
    /// Panics if `target` differs in size, which is a bug in the caller.
    pub(crate) fn encode_copy_to(&self, encoder: &mut CommandEncoder, target: &GpuImage) {
        assert_eq!(
            target.size, self.size,
            "a copy needs images of the same size"
        );
        encoder.copy_buffer_to_buffer(&self.buffer, 0, &target.buffer, 0, None);
    }

    /// Copies the image back to the CPU, after all work submitted so far has finished.
    ///
    /// Blocks until the copy is done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while finishing its work or mapping the copy.
    pub fn read_back(&self, gpu: &GpuContext) -> Result<LinearImage, GpuError> {
        let pixels = read_buffer::<f32>(gpu, &self.buffer)?;
        Ok(LinearImage::from_pixels(self.size, pixels)?)
    }
}

// Hand-written so the format reads like the other image types.
impl fmt::Debug for GpuImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GpuImage")
            .field("size", &self.size)
            .field("format", &"linear RGBA f32, GPU storage buffer")
            .finish_non_exhaustive()
    }
}
