//! Errors from opening the GPU and moving images to and from it.

use wgpu::{BufferAsyncError, MapRangeError, PollError, RequestAdapterError, RequestDeviceError};

use crate::byte_size::ByteSize;
use crate::raster::{ImageSize, PixelBufferLengthError};

/// Error returned when GPU work cannot be done.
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
    /// An image is too large for one GPU buffer.
    #[error("a {image_size} image needs {needed}, but the GPU's largest buffer is {max}")]
    TooLarge {
        /// The image's size in pixels.
        image_size: ImageSize,
        /// The buffer size the image needs.
        needed: ByteSize,
        /// The largest buffer the GPU can create.
        max: ByteSize,
    },
    /// An image with no pixels cannot be stored in a GPU buffer.
    #[error("cannot put an empty {0} image on the GPU")]
    Empty(ImageSize),
    /// Waiting for the GPU to finish failed, e.g. because the device was lost.
    #[error("waiting for the GPU failed")]
    Poll(#[source] PollError),
    /// Results could not be mapped for reading on the CPU.
    #[error("cannot read results back from the GPU")]
    Map(#[source] BufferAsyncError),
    /// The mapped results could not be accessed.
    #[error("cannot access results read back from the GPU")]
    MapRange(#[source] MapRangeError),
    /// Stacking finished before any frame was added.
    #[error("no frames were added")]
    NoFrames,
    /// The read-back data did not match the image size.
    #[error("the GPU returned a malformed image")]
    PixelBuffer(#[from] PixelBufferLengthError),
}
