//! A rectangle of whole pixels inside an image, and cropping pixel buffers to one.

use std::fmt;

use super::ImageSize;

/// A rectangle of whole pixels: `size` pixels whose top-left pixel is at (`x`, `y`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PixelRect {
    /// Column of the left-most pixel.
    pub(crate) x: u32,
    /// Row of the top pixel.
    pub(crate) y: u32,
    /// Width and height in pixels.
    pub(crate) size: ImageSize,
}

impl PixelRect {
    /// The rectangle of `size` pixels whose top-left pixel is at (`x`, `y`).
    pub(crate) const fn new(x: u32, y: u32, size: ImageSize) -> Self {
        Self { x, y, size }
    }

    /// Whether the rectangle lies entirely inside an image of `size`.
    pub(crate) fn fits_in(&self, size: ImageSize) -> bool {
        let right = u64::from(self.x) + u64::from(self.size.width);
        let bottom = u64::from(self.y) + u64::from(self.size.height);
        right <= u64::from(size.width) && bottom <= u64::from(size.height)
    }
}

impl fmt::Display for PixelRect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at ({}, {})", self.size, self.x, self.y)
    }
}

/// Keeps only the pixels of `rect`, moving them to the front of `values` in place,
/// so no second buffer is needed. `values` holds `channels` values per pixel of an
/// image of `size`, row by row from the top-left.
///
/// # Panics
///
/// Panics if `rect` doesn't fit inside `size`, or `values` doesn't match `size`.
pub(crate) fn crop_in_place<T: Copy>(
    values: &mut Vec<T>,
    size: ImageSize,
    rect: PixelRect,
    channels: usize,
) {
    assert!(rect.fits_in(size), "{rect} doesn't fit in a {size} image");
    assert_eq!(
        values.len(),
        size.pixel_count() * channels,
        "the buffer must hold {channels} values per pixel of a {size} image"
    );
    let source_row_len = size.row_len() * channels;
    let row_len = rect.size.row_len() * channels;
    let left = rect.x as usize * channels;
    let top = rect.y as usize;
    // Each row moves to an earlier position, so earlier moves never overwrite rows still to come.
    for row in 0..rect.size.height as usize {
        let source = (top + row) * source_row_len + left;
        values.copy_within(source..source + row_len, row * row_len);
    }
    values.truncate(rect.size.pixel_count() * channels);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_keeps_the_rectangle_in_row_order() {
        // 4 × 3, two channels: each pixel holds its index twice.
        let size = ImageSize::new(4, 3);
        let mut values: Vec<u16> = (0..12).flat_map(|index| [index, index]).collect();
        crop_in_place(
            &mut values,
            size,
            PixelRect::new(1, 1, ImageSize::new(2, 2)),
            2,
        );
        assert_eq!(values, [5, 5, 6, 6, 9, 9, 10, 10]);
    }

    #[test]
    fn fits_in_checks_every_edge() {
        let size = ImageSize::new(4, 3);
        assert!(PixelRect::new(0, 0, size).fits_in(size));
        assert!(!PixelRect::new(1, 0, size).fits_in(size));
        assert!(!PixelRect::new(0, 1, ImageSize::new(4, 3)).fits_in(size));
    }
}
