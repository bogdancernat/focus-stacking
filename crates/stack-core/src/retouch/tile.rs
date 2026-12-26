//! The squares a result is divided into for retouching, so a stroke changes, keeps and
//! uploads only the parts it touches.

use std::ops::Range;

use super::brush::Brush;
use super::stroke::Segment;
use crate::raster::{ImageSize, PixelRect};

/// Side of a tile, in pixels. A small brush touches a few of them, at 256 KB each,
/// and a 20 MP image has only about 1200.
pub(crate) const TILE_SIDE: u32 = 128;

/// One tile of an image, by column and row. Tiles at the right and bottom edges may be
/// smaller than [`TILE_SIDE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct TileIndex {
    pub(crate) column: u32,
    pub(crate) row: u32,
}

impl TileIndex {
    /// The pixels the tile covers in an image of `size`, or `None` if it lies outside.
    pub(crate) fn area(self, size: ImageSize) -> Option<PixelRect> {
        let x = self.column.checked_mul(TILE_SIDE)?;
        let y = self.row.checked_mul(TILE_SIDE)?;
        if x >= size.width || y >= size.height {
            return None;
        }
        let tile_size = ImageSize::new(
            TILE_SIDE.min(size.width - x),
            TILE_SIDE.min(size.height - y),
        );
        Some(PixelRect::new(x, y, tile_size))
    }

    /// The tiles of an image of `size` that `brush` may cover when moved along `segment`.
    pub(super) fn near(segment: &Segment, brush: Brush, size: ImageSize) -> Vec<Self> {
        let (from, to, radius) = (segment.from, segment.to, brush.radius);
        let columns = tiles_along(
            from.x.min(to.x) - radius,
            from.x.max(to.x) + radius,
            size.width,
        );
        let rows = tiles_along(
            from.y.min(to.y) - radius,
            from.y.max(to.y) + radius,
            size.height,
        );
        rows.flat_map(|row| columns.clone().map(move |column| Self { column, row }))
            .collect()
    }
}

/// The tiles from `min` to `max` along an axis of `len` pixels.
fn tiles_along(min: f32, max: f32, len: u32) -> Range<u32> {
    // Casting to an unsigned integer turns negative values into 0.
    let start = min.floor() as u32;
    let end = (max.ceil() as u32).min(len);
    if start >= end {
        return 0..0;
    }
    start / TILE_SIDE..end.div_ceil(TILE_SIDE)
}
