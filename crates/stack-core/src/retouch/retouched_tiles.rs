//! The parts of a result that were retouched, apart from the result itself.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use super::tile::TileIndex;
use crate::raster::{ImageSize, LinearImage, PixelRect};

/// The interleaved RGBA values of one tile. Shared between the image as it is now and
/// the history, and never changed once made: a stroke makes new ones.
pub(crate) type TilePixels = Arc<Vec<f32>>;

/// The retouched parts of a result, as the tiles that strokes touched.
#[derive(PartialEq)]
pub struct RetouchedTiles {
    pub(crate) size: ImageSize,
    pub(crate) tiles: BTreeMap<TileIndex, TilePixels>,
}

impl RetouchedTiles {
    /// No retouches, for a result of `size`.
    pub(crate) fn none(size: ImageSize) -> Self {
        Self {
            size,
            tiles: BTreeMap::new(),
        }
    }

    /// Whether nothing is retouched.
    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    /// Puts the retouched parts into `image`, the result they belong to.
    ///
    /// # Panics
    ///
    /// Panics if `image` has another size than that result.
    pub(crate) fn apply_to(&self, image: &mut LinearImage) {
        let size = image.size();
        assert_eq!(
            size, self.size,
            "retouches belong to a result of their size"
        );
        for (tile, pixels) in &self.tiles {
            let Some(area) = tile.area(size) else {
                continue;
            };
            let row_len = area.size.row_len() * LinearImage::CHANNELS;
            for (values, row) in pixels.chunks_exact(row_len).zip(0..) {
                image.pixels_mut()[row_in(size, area, row)].copy_from_slice(values);
            }
        }
    }
}

/// The pixels of `image` inside `area`, which must fit in it.
pub(super) fn copied_area(image: &LinearImage, area: PixelRect) -> Vec<f32> {
    let mut pixels = Vec::with_capacity(area.size.pixel_count() * LinearImage::CHANNELS);
    for row in 0..area.size.height {
        pixels.extend_from_slice(&image.pixels()[row_in(image.size(), area, row)]);
    }
    pixels
}

/// Where row `row` of `area` lies in the values of an image of `size`.
pub(super) fn row_in(size: ImageSize, area: PixelRect, row: u32) -> std::ops::Range<usize> {
    let first_pixel = (area.y + row) as usize * size.row_len() + area.x as usize;
    let start = first_pixel * LinearImage::CHANNELS;
    start..start + area.size.row_len() * LinearImage::CHANNELS
}

// Hand-written so debug output never dumps pixel values.
impl fmt::Debug for RetouchedTiles {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RetouchedTiles")
            .field("size", &self.size)
            .field("tiles", &self.tiles.len())
            .finish_non_exhaustive()
    }
}
