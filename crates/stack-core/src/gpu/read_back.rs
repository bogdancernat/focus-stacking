//! Copying a GPU buffer's contents back to the CPU.

use std::sync::mpsc;

use bytemuck::Pod;
use wgpu::{Buffer, BufferDescriptor, BufferUsages, CommandEncoderDescriptor, MapMode, PollType};

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;

/// Copies all of `buffer` back to the CPU as values of `T`, after all work submitted
/// so far has finished. Blocks until the copy is done.
///
/// The buffer needs `COPY_SRC` usage, and its length must be a multiple of `T`'s size.
///
/// # Errors
///
/// Returns [`GpuError`] when the GPU fails while finishing its work or mapping the copy.
pub(crate) fn read_buffer<T: Pod>(gpu: &GpuContext, buffer: &Buffer) -> Result<Vec<T>, GpuError> {
    let byte_len = buffer.size();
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
    encoder.copy_buffer_to_buffer(buffer, 0, &staging, 0, byte_len);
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

    let value_count = usize::try_from(byte_len).unwrap_or(usize::MAX) / size_of::<T>();
    let mut values = vec![T::zeroed(); value_count];
    {
        let view = staging.get_mapped_range(..).map_err(GpuError::MapRange)?;
        // Copying into a `T` buffer avoids relying on the mapping's alignment.
        bytemuck::cast_slice_mut(&mut values).copy_from_slice(&view);
    }
    staging.unmap();
    Ok(values)
}
