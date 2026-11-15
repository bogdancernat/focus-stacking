//! In-memory image types shared by every pipeline stage.

mod image_size;
mod linear_image;
mod preview_image;
pub(crate) mod srgb;

pub use image_size::ImageSize;
pub use linear_image::{LinearImage, PixelBufferLengthError};
pub use preview_image::PreviewImage;
