//! Width and height of an image.

use std::fmt;

/// Width and height of an image, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageSize {
    /// Number of pixel columns.
    pub width: u32,
    /// Number of pixel rows.
    pub height: u32,
}

impl ImageSize {
    /// Creates a size of `width` × `height` pixels.
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// Total number of pixels (width × height).
    pub fn pixel_count(&self) -> usize {
        to_usize(self.width) * to_usize(self.height)
    }

    /// Half this size, rounded up: the size of the next pyramid level.
    pub(crate) fn halved(self) -> Self {
        Self::new(self.width.div_ceil(2), self.height.div_ceil(2))
    }

    /// Number of pixels per row, for indexing into pixel buffers.
    pub(crate) fn row_len(&self) -> usize {
        to_usize(self.width)
    }
}

impl fmt::Display for ImageSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}×{}", self.width, self.height)
    }
}

/// Converts a pixel dimension to `usize`, for buffer lengths and indexing.
fn to_usize(value: u32) -> usize {
    usize::try_from(value).expect("u32 always fits in usize on 64-bit targets")
}
