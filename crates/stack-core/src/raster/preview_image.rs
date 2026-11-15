//! An 8-bit sRGB image for display, such as a camera's embedded preview.

use std::fmt;

use super::{ImageSize, PixelBufferLengthError};

/// An 8-bit sRGB image stored as interleaved RGBA bytes, for display only.
///
/// Unlike [`LinearImage`](super::LinearImage), its values are gamma-encoded,
/// so it is never blended or stacked. It does not implement `Clone`, because
/// a full-size preview takes tens of megabytes.
pub struct PreviewImage {
    size: ImageSize,
    pixels: Vec<u8>,
}

impl PreviewImage {
    /// Number of bytes per pixel: red, green, blue, alpha.
    pub const CHANNELS: usize = 4;

    /// Wraps an existing interleaved RGBA buffer without copying it.
    ///
    /// # Errors
    ///
    /// Returns [`PixelBufferLengthError`] when the buffer length doesn't match `size`.
    pub fn from_pixels(size: ImageSize, pixels: Vec<u8>) -> Result<Self, PixelBufferLengthError> {
        let expected = size.pixel_count() * Self::CHANNELS;
        if pixels.len() != expected {
            return Err(PixelBufferLengthError {
                size,
                expected,
                actual: pixels.len(),
            });
        }
        Ok(Self { size, pixels })
    }

    /// Width and height in pixels.
    pub fn size(&self) -> ImageSize {
        self.size
    }

    /// Interleaved RGBA bytes, row by row, starting at the top-left pixel.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Consumes the image and returns its buffer, so it can be handed on without copying.
    pub fn into_pixels(self) -> Vec<u8> {
        self.pixels
    }
}

// Hand-written so debug output never dumps millions of pixel values.
impl fmt::Debug for PreviewImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreviewImage")
            .field("size", &self.size)
            .field("format", &"sRGB RGBA u8")
            .finish_non_exhaustive()
    }
}
