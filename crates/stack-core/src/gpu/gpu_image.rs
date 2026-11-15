//! A linear image in GPU memory, and copying images between the CPU and the GPU.

use std::fmt;
use std::sync::mpsc;

use wgpu::{Buffer, BufferDescriptor, BufferUsages, CommandEncoderDescriptor, MapMode, PollType};

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use crate::byte_size::ByteSize;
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
        let size = image.size();
        let byte_len = buffer_len(gpu, size)?;
        let buffer = gpu.device().create_buffer(&BufferDescriptor {
            label: Some("linear image"),
            size: byte_len,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        gpu.queue()
            .write_buffer(&buffer, 0, bytemuck::cast_slice(image.pixels()));
        Ok(Self { size, buffer })
    }

    /// Width and height in pixels.
    pub fn size(&self) -> ImageSize {
        self.size
    }

    /// Copies the image back to the CPU, after all work submitted so far has finished.
    ///
    /// Blocks until the copy is done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while finishing its work or mapping the copy.
    pub fn read_back(&self, gpu: &GpuContext) -> Result<LinearImage, GpuError> {
        let byte_len = self.buffer.size();
        let staging = gpu.device().create_buffer(&BufferDescriptor {
            label: Some("read back"),
            size: byte_len,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = gpu
            .device()
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("read back"),
            });
        encoder.copy_buffer_to_buffer(&self.buffer, 0, &staging, 0, byte_len);
        gpu.queue().submit([encoder.finish()]);

        let (sender, receiver) = mpsc::channel();
        staging.map_async(MapMode::Read, .., move |result| {
            // The receiver waits below, so the send cannot fail.
            let _ = sender.send(result);
        });
        gpu.device()
            .poll(PollType::wait_indefinitely())
            .map_err(GpuError::Poll)?;
        let mapped = receiver
            .recv()
            .expect("wgpu calls map_async's callback before poll(Wait) returns");
        mapped.map_err(GpuError::Map)?;

        let mut pixels = vec![0.0_f32; self.size.pixel_count() * LinearImage::CHANNELS];
        {
            let view = staging.get_mapped_range(..).map_err(GpuError::MapRange)?;
            // Copying into an `f32` buffer avoids relying on the mapping's alignment.
            bytemuck::cast_slice_mut(&mut pixels).copy_from_slice(&view);
        }
        staging.unmap();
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

/// The buffer length an image of `size` needs, checked against the GPU's limit.
fn buffer_len(gpu: &GpuContext, size: ImageSize) -> Result<u64, GpuError> {
    if size.pixel_count() == 0 {
        return Err(GpuError::Empty(size));
    }
    let max = gpu.max_buffer_size();
    let needed = u64::try_from(size.pixel_count())
        .ok()
        .and_then(|pixels| pixels.checked_mul(BYTES_PER_PIXEL))
        .unwrap_or(u64::MAX);
    if needed > max.0 {
        return Err(GpuError::TooLarge {
            image_size: size,
            needed: ByteSize(needed),
            max,
        });
    }
    Ok(needed)
}
