//! A single-channel luminance image on the CPU, as alignment works on.

use std::fmt;

use rayon::iter::{IndexedParallelIterator, IntoParallelRefMutIterator, ParallelIterator};
use rayon::slice::{ParallelSlice, ParallelSliceMut};

use crate::raster::{ImageSize, LinearImage, PixelBufferLengthError, luminance};

/// Pixels averaged into one when halving: a 2 × 2 block.
const BLOCK_PIXELS: f32 = 4.0;

/// The linear luminance of each pixel, row by row from the top-left.
///
/// Pixel `(x, y)` covers the continuous area `[x, x + 1) × [y, y + 1)`, so its centre
/// is at `(x + 0.5, y + 0.5)`. Not `Clone`, like the other image buffers.
pub(crate) struct GrayImage {
    size: ImageSize,
    values: Vec<f32>,
}

impl GrayImage {
    /// Wraps `values`, one per pixel of `size`.
    ///
    /// # Errors
    ///
    /// Returns [`PixelBufferLengthError`] when the length doesn't match `size`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "frames come from `from_linear`; tests build images by hand"
        )
    )]
    pub(crate) fn new(size: ImageSize, values: Vec<f32>) -> Result<Self, PixelBufferLengthError> {
        if values.len() != size.pixel_count() {
            return Err(PixelBufferLengthError {
                size,
                expected: size.pixel_count(),
                actual: values.len(),
            });
        }
        Ok(Self { size, values })
    }

    /// The luminance of each pixel of `image`.
    pub(crate) fn from_linear(image: &LinearImage) -> Self {
        let mut values = vec![0.0; image.size().pixel_count()];
        values
            .par_iter_mut()
            .zip(image.pixels().par_chunks_exact(LinearImage::CHANNELS))
            .for_each(|(value, pixel)| *value = luminance(pixel));
        Self {
            size: image.size(),
            values,
        }
    }

    /// Width and height in pixels.
    pub(crate) fn size(&self) -> ImageSize {
        self.size
    }

    /// The values, row by row from the top-left.
    pub(crate) fn values(&self) -> &[f32] {
        &self.values
    }

    /// The bilinearly interpolated value at pixel-index coordinates `(x, y)`, where
    /// `(0, 0)` is the top-left pixel's centre. `None` outside the pixel centres' span.
    pub(crate) fn sample(&self, x: f64, y: f64) -> Option<f32> {
        let last_x = f64::from(self.size.width) - 1.0;
        let last_y = f64::from(self.size.height) - 1.0;
        if !(0.0..=last_x).contains(&x) || !(0.0..=last_y).contains(&y) {
            return None;
        }
        // In range after the check above, so the casts cannot truncate or wrap.
        let (left, top) = (x.floor() as usize, y.floor() as usize);
        let right = (left + 1).min(self.size.row_len() - 1);
        let bottom = (top + 1).min(self.size.height as usize - 1);
        let (fx, fy) = ((x - x.floor()) as f32, (y - y.floor()) as f32);

        let at = |column: usize, row: usize| self.values[row * self.size.row_len() + column];
        let upper = at(left, top) + fx * (at(right, top) - at(left, top));
        let lower = at(left, bottom) + fx * (at(right, bottom) - at(left, bottom));
        Some(upper + fy * (lower - upper))
    }

    /// The horizontal and vertical gradients, as central differences.
    /// Pixels past the edge repeat the edge pixel.
    pub(crate) fn gradients(&self) -> (Self, Self) {
        let width = self.size.row_len();
        let height = self.size.height as usize;
        let mut along_x = vec![0.0; self.values.len()];
        let mut along_y = vec![0.0; self.values.len()];
        if width == 0 {
            return (self.with_values(along_x), self.with_values(along_y));
        }
        let row = |y: usize| &self.values[y * width..][..width];
        along_x
            .par_chunks_exact_mut(width)
            .zip(along_y.par_chunks_exact_mut(width))
            .enumerate()
            .for_each(|(y, (gx, gy))| {
                let (above, centre, below) = (
                    row(y.saturating_sub(1)),
                    row(y),
                    row((y + 1).min(height - 1)),
                );
                for x in 0..width {
                    let (left, right) = (x.saturating_sub(1), (x + 1).min(width - 1));
                    gx[x] = (centre[right] - centre[left]) / 2.0;
                    gy[x] = (below[x] - above[x]) / 2.0;
                }
            });
        (self.with_values(along_x), self.with_values(along_y))
    }

    fn with_values(&self, values: Vec<f32>) -> Self {
        Self {
            size: self.size,
            values,
        }
    }

    /// The image at half the width and height, each pixel the average of a 2 × 2 block.
    ///
    /// An odd last row or column is dropped, so continuous coordinates scale by
    /// exactly 2: point `p` here is point `p / 2` in the result.
    pub(crate) fn half_size(&self) -> Self {
        let size = ImageSize::new(self.size.width / 2, self.size.height / 2);
        let width = size.row_len();
        let source_width = self.size.row_len();
        let mut values = vec![0.0; size.pixel_count()];
        if width == 0 {
            return Self { size, values };
        }
        values
            .par_chunks_exact_mut(width)
            .enumerate()
            .for_each(|(y, row)| {
                let top = &self.values[2 * y * source_width..][..source_width];
                let bottom = &self.values[(2 * y + 1) * source_width..][..source_width];
                for (x, value) in row.iter_mut().enumerate() {
                    let block = top[2 * x] + top[2 * x + 1] + bottom[2 * x] + bottom[2 * x + 1];
                    *value = block / BLOCK_PIXELS;
                }
            });
        Self { size, values }
    }
}

// Hand-written so debug output never dumps millions of values.
impl fmt::Debug for GrayImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GrayImage")
            .field("size", &self.size)
            .field("format", &"luminance f32")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_linear_takes_luminance() {
        let green = LinearImage::from_pixels(ImageSize::new(1, 1), vec![0.0, 1.0, 0.0, 1.0]);
        let gray = GrayImage::from_linear(&green.unwrap());
        assert!((gray.values()[0] - 0.7152).abs() < 1e-6);
    }

    #[test]
    fn half_size_averages_blocks_and_drops_odd_edges() {
        // 5 × 3: the last column and the last row are dropped.
        let values = vec![
            1.0, 3.0, 10.0, 20.0, 99.0, //
            5.0, 7.0, 30.0, 40.0, 99.0, //
            99.0, 99.0, 99.0, 99.0, 99.0,
        ];
        let gray = GrayImage::new(ImageSize::new(5, 3), values).unwrap();
        let half = gray.half_size();
        assert_eq!(half.size(), ImageSize::new(2, 1));
        assert_eq!(half.values(), &[4.0, 25.0]);
    }
}
