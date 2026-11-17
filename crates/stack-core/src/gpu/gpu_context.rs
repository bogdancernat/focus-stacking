//! The GPU device and queue that every GPU stage runs on.

use wgpu::{
    Adapter, Device, DeviceDescriptor, Instance, InstanceDescriptor, PowerPreference, Queue,
    RequestAdapterOptions,
};

use super::gpu_error::GpuError;
use crate::byte_size::ByteSize;
use crate::raster::ImageSize;

/// A GPU device and its queue, shared by every GPU stage.
///
/// Cheap to clone: wgpu's handles are reference-counted.
#[derive(Debug, Clone)]
pub struct GpuContext {
    device: Device,
    queue: Queue,
    name: String,
}

impl GpuContext {
    /// Opens the system's high-performance GPU without a window, e.g. for the CLI.
    ///
    /// Requests the adapter's full limits, like [`GpuContext::open_on`]. Honours wgpu's environment variables,
    /// such as `WGPU_BACKEND`. Blocks until the device is open.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when no GPU is available or it refuses to open a device.
    pub fn headless() -> Result<Self, GpuError> {
        pollster::block_on(open_headless())
    }

    /// Opens a device of its own on an adapter the app already has, such as eframe's.
    ///
    /// Stacking must not share the window's device: wgpu resizes a window only once
    /// that device's queue is idle, and fails if another thread submits meanwhile.
    /// Requests the same full limits as [`GpuContext::headless`]. Blocks until the
    /// device is open.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError::RequestDevice`] when the GPU refuses to open a device.
    pub fn open_on(adapter: &Adapter) -> Result<Self, GpuError> {
        pollster::block_on(open_device(adapter))
    }

    /// The device, for creating buffers, textures and pipelines.
    pub fn device(&self) -> &Device {
        &self.device
    }

    /// The queue, for uploading data and submitting work.
    pub fn queue(&self) -> &Queue {
        &self.queue
    }

    /// A short description of the GPU, such as `Apple M1 Max (Metal)`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The largest buffer the device can create and bind to a shader as storage.
    pub fn max_buffer_size(&self) -> ByteSize {
        let limits = self.device.limits();
        ByteSize(
            limits
                .max_buffer_size
                .min(limits.max_storage_buffer_binding_size),
        )
    }

    /// The length in bytes of a storage buffer holding `bytes_per_pixel` for each pixel of `size`.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError::Empty`] for an image with no pixels, and
    /// [`GpuError::TooLarge`] when the buffer would exceed [`GpuContext::max_buffer_size`].
    pub(crate) fn storage_buffer_len(
        &self,
        size: ImageSize,
        bytes_per_pixel: u64,
    ) -> Result<u64, GpuError> {
        if size.pixel_count() == 0 {
            return Err(GpuError::Empty(size));
        }
        let max = self.max_buffer_size();
        let needed = u64::try_from(size.pixel_count())
            .ok()
            .and_then(|pixels| pixels.checked_mul(bytes_per_pixel))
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
}

async fn open_headless() -> Result<GpuContext, GpuError> {
    let instance = Instance::new(InstanceDescriptor::new_without_display_handle_from_env());
    let options = RequestAdapterOptions {
        power_preference: PowerPreference::HighPerformance,
        ..Default::default()
    };
    let adapter = instance
        .request_adapter(&options)
        .await
        .map_err(GpuError::NoAdapter)?;
    let context = open_device(&adapter).await?;
    tracing::info!(
        "Using GPU {}, headless, max buffer {}",
        context.name(),
        context.max_buffer_size()
    );
    Ok(context)
}

/// Opens a device with the adapter's full limits, because a 20 MP frame (320 MB) is
/// larger than wgpu's default 256 MB buffer limit.
async fn open_device(adapter: &Adapter) -> Result<GpuContext, GpuError> {
    let info = adapter.get_info();
    let descriptor = DeviceDescriptor {
        label: Some("stacking"),
        required_limits: adapter.limits(),
        ..Default::default()
    };
    let (device, queue) = adapter
        .request_device(&descriptor)
        .await
        .map_err(|source| GpuError::RequestDevice {
            name: info.name.clone(),
            source,
        })?;
    Ok(GpuContext {
        device,
        queue,
        name: format!("{} ({:?})", info.name, info.backend),
    })
}
