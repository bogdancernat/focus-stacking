//! An 8-bit sRGB image for display, such as a camera's embedded preview.

use std::fmt;

use image::{DynamicImage, ImageBuffer, Rgba, imageops};
use rayon::iter::{IndexedParallelIterator, ParallelIterator};
use rayon::slice::{ParallelSlice, ParallelSliceMut};

use super::{DisplayLook, ImageSize, LinearImage, Orientation, PixelBufferLengthError, srgb};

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

    /// Takes over an image decoded from a file, such as a JPEG or a PNG, converted to
    /// RGBA if it isn't already.
    pub(crate) fn from_decoded(decoded: DynamicImage) -> Self {
        let rgba = decoded.into_rgba8();
        let size = ImageSize::new(rgba.width(), rgba.height());
        Self {
            size,
            pixels: rgba.into_raw(),
        }
    }

    /// Converts a linear image to 8-bit sRGB for display, rendered with `look` and then
    /// clipped to `0.0..=1.0`.
    ///
    /// Runs on rayon's thread pool.
    pub fn from_linear(image: &LinearImage, look: DisplayLook<'_>) -> Self {
        let mut pixels = vec![0; image.pixels().len()];
        pixels
            .par_chunks_exact_mut(Self::CHANNELS)
            .zip(image.pixels().par_chunks_exact(LinearImage::CHANNELS))
            .for_each(|(display, linear)| encode_pixel(linear, look, display));
        Self {
            size: image.size(),
            pixels,
        }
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

    /// Shrinks the image to fit within `max_edge` × `max_edge` pixels, keeping its aspect ratio.
    ///
    /// An image that already fits is returned unchanged, without copying.
    pub fn into_thumbnail(self, max_edge: u32) -> Self {
        if fitted_size(self.size, max_edge) == self.size {
            return self;
        }
        self.thumbnail(max_edge)
    }

    /// A copy shrunk to fit within `max_edge` × `max_edge` pixels, keeping its aspect
    /// ratio, while the image itself is kept.
    pub fn thumbnail(&self, max_edge: u32) -> Self {
        let size = fitted_size(self.size, max_edge);
        if size == self.size {
            // Cloned only when it already fits, so it is at most thumbnail-sized.
            return Self {
                size,
                pixels: self.pixels.clone(),
            };
        }
        let ImageSize { width, height } = self.size;
        let full = ImageBuffer::<Rgba<u8>, &[u8]>::from_raw(width, height, &self.pixels)
            .expect("a PreviewImage always holds width × height × 4 bytes");
        let small = imageops::thumbnail(&full, size.width, size.height);
        Self {
            size,
            pixels: small.into_raw(),
        }
    }

    /// Turns or mirrors the image as `orientation` asks, so it shows upright.
    ///
    /// An upright image is returned unchanged, without copying. Otherwise the pixels
    /// move to a new buffer, since a quarter turn moves every pixel to another row;
    /// an 8-bit preview is a quarter of a linear image's size. Runs on rayon's thread pool.
    pub fn upright(self, orientation: Orientation) -> Self {
        if orientation == Orientation::Upright {
            return self;
        }
        let size = orientation.upright_size(self.size);
        let row_bytes = size.width as usize * Self::CHANNELS;
        let mut pixels = vec![0; self.pixels.len()];
        pixels
            .par_chunks_exact_mut(row_bytes)
            .enumerate()
            .for_each(|(y, row)| {
                let (row_pixels, _) = row.as_chunks_mut::<{ Self::CHANNELS }>();
                for (x, pixel) in row_pixels.iter_mut().enumerate() {
                    // Both fit in u32: they index an image whose sides are u32.
                    let (from_x, from_y) = orientation.stored_pixel(x as u32, y as u32, self.size);
                    let from = (from_y as usize * self.size.width as usize + from_x as usize)
                        * Self::CHANNELS;
                    pixel.copy_from_slice(&self.pixels[from..from + Self::CHANNELS]);
                }
            });
        Self { size, pixels }
    }
}

/// Renders one linear RGBA pixel with `look` and encodes it as 8-bit sRGB RGBA.
fn encode_pixel(linear: &[f32], look: DisplayLook<'_>, display: &mut [u8]) {
    let &[red, green, blue, alpha] = linear else {
        unreachable!("pixels are chunked by 4 values, got {}", linear.len());
    };
    let [red, green, blue] = look.apply([red, green, blue]);
    display.copy_from_slice(&[
        srgb::encode_byte(red),
        srgb::encode_byte(green),
        srgb::encode_byte(blue),
        srgb::alpha_byte(alpha),
    ]);
}

/// The largest size with the aspect ratio of `size` that fits within `max_edge` × `max_edge`.
fn fitted_size(size: ImageSize, max_edge: u32) -> ImageSize {
    let longest = size.width.max(size.height);
    if longest <= max_edge {
        return size;
    }
    let scale = |edge: u32| {
        let scaled = u64::from(edge) * u64::from(max_edge) / u64::from(longest);
        // At most `max_edge`, since `edge <= longest`; at least 1 so the image never vanishes.
        u32::try_from(scaled).unwrap_or(max_edge).max(1)
    };
    ImageSize::new(scale(size.width), scale(size.height))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fitted_size_keeps_aspect_ratio_and_never_upscales() {
        let fit = |width, height| fitted_size(ImageSize::new(width, height), 256);
        assert_eq!(fit(4000, 3000), ImageSize::new(256, 192));
        assert_eq!(fit(3000, 4000), ImageSize::new(192, 256));
        assert_eq!(fit(100, 50), ImageSize::new(100, 50));
        assert_eq!(fit(9000, 1), ImageSize::new(256, 1));
    }
}
