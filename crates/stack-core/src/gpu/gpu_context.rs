//! The GPU device and queue that every GPU stage runs on.

use wgpu::{
    AdapterInfo, Device, DeviceDescriptor, Instance, InstanceDescriptor, PowerPreference, Queue,
    RequestAdapterError, RequestAdapterOptions, RequestDeviceError,
};

use crate::byte_size::ByteSize;

/// Error returned when no usable GPU can be opened.
#[derive(Debug, thiserror::Error)]
pub enum GpuError {
    /// The system has no GPU that wgpu can use.
    #[error("no GPU is available")]
    NoAdapter(#[source] RequestAdapterError),
    /// The GPU was found but refused to open a device.
    #[error("cannot open the GPU {name}")]
    RequestDevice {
        /// The GPU's name.
        name: String,
        /// Why the device could not be opened.
        #[source]
        source: RequestDeviceError,
    },
}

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
    /// Requests the adapter's full limits, because a 20 MP frame (320 MB) is larger
    /// than wgpu's default 256 MB buffer limit. Honours wgpu's environment variables,
    /// such as `WGPU_BACKEND`. Blocks until the device is open.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when no GPU is available or it refuses to open a device.
    pub fn headless() -> Result<Self, GpuError> {
        pollster::block_on(open_headless())
    }

    /// Wraps a device the app already opened, such as eframe's, so results can be
    /// drawn without copying them back to the CPU.
    ///
    /// The device needs limits large enough for whole frames, as [`GpuContext::headless`] requests.
    pub fn from_device(device: Device, queue: Queue, info: &AdapterInfo) -> Self {
        Self {
            device,
            queue,
            name: format!("{} ({:?})", info.name, info.backend),
        }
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

    /// The largest buffer the device can create.
    pub fn max_buffer_size(&self) -> ByteSize {
        ByteSize(self.device.limits().max_buffer_size)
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

    let context = GpuContext::from_device(device, queue, &info);
    tracing::info!(
        "Using GPU {}, headless, max buffer {}",
        context.name(),
        context.max_buffer_size()
    );
    Ok(context)
}
