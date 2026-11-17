//! The in-memory image format every pipeline stage works in.

use std::fmt;

use rayon::iter::ParallelIterator;
use rayon::slice::ParallelSliceMut;

use super::ImageSize;
use super::pixel_rect::{PixelRect, crop_in_place};

/// An image in linear light (no gamma curve), stored as interleaved RGBA `f32` values.
///
/// - Linear values are needed for physically correct blending.
/// - RGBA (rather than RGB) matches the GPU's `Rgba32Float` texture format, so
///   frames upload without conversion. Alpha is unused and kept at 1.0.
///
/// A 20 MP frame takes about 320 MB, so this type deliberately does not
/// implement `Clone`: move it or borrow its pixels instead.
pub struct LinearImage {
    size: ImageSize,
    pixels: Vec<f32>,
}

impl LinearImage {
    /// Number of `f32` values per pixel: red, green, blue, alpha.
    pub const CHANNELS: usize = 4;

    /// Creates an image with every value set to 0.0, e.g. for accumulators.
    pub fn zeroed(size: ImageSize) -> Self {
        Self {
            size,
            pixels: vec![0.0; Self::value_count(size)],
        }
    }

    /// Wraps an existing interleaved RGBA buffer without copying it.
    ///
    /// # Errors
    ///
    /// Returns [`PixelBufferLengthError`] when the buffer length doesn't match `size`.
    pub fn from_pixels(size: ImageSize, pixels: Vec<f32>) -> Result<Self, PixelBufferLengthError> {
        let expected = Self::value_count(size);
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

    /// Interleaved RGBA values, row by row, starting at the top-left pixel.
    pub fn pixels(&self) -> &[f32] {
        &self.pixels
    }

    /// Mutable access to the interleaved RGBA values.
    pub fn pixels_mut(&mut self) -> &mut [f32] {
        &mut self.pixels
    }

    /// Multiplies every pixel's red, green and blue by `factor`. Alpha stays as it is.
    pub(crate) fn scale_color(&mut self, factor: f32) {
        self.pixels
            .par_chunks_exact_mut(Self::CHANNELS)
            .for_each(|pixel| pixel[..3].iter_mut().for_each(|value| *value *= factor));
    }

    /// Consumes the image and returns its buffer, so the memory can be reused.
    pub fn into_pixels(self) -> Vec<f32> {
        self.pixels
    }

    /// The pixels inside `rect`, in this image's buffer, so no second buffer is needed.
    ///
    /// # Panics
    ///
    /// Panics if `rect` doesn't fit inside the image.
    pub(crate) fn cropped(mut self, rect: PixelRect) -> Self {
        crop_in_place(&mut self.pixels, self.size, rect, Self::CHANNELS);
        Self {
            size: rect.size,
            pixels: self.pixels,
        }
    }

    fn value_count(size: ImageSize) -> usize {
        size.pixel_count() * Self::CHANNELS
    }
}

// Hand-written so debug output never dumps millions of pixel values.
impl fmt::Debug for LinearImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LinearImage")
            .field("size", &self.size)
            .field("format", &"linear RGBA f32")
            .finish_non_exhaustive()
    }
}

/// Error returned when a pixel buffer's length doesn't match the image size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a {size} RGBA image needs {expected} values, but the buffer has {actual}")]
pub struct PixelBufferLengthError {
    /// The image size the buffer was meant for.
    pub size: ImageSize,
    /// The number of `f32` values that size needs.
    pub expected: usize,
    /// The number of `f32` values the buffer actually had.
    pub actual: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_pixels_checks_buffer_length() {
        let size = ImageSize::new(2, 3);
        assert!(LinearImage::from_pixels(size, vec![0.0; 24]).is_ok());

        let error = LinearImage::from_pixels(size, vec![0.0; 23]).unwrap_err();
        let want = PixelBufferLengthError {
            size,
            expected: 24,
            actual: 23,
        };
        assert_eq!(error, want);
    }
}
