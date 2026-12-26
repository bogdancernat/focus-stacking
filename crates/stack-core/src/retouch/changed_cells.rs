//! Where a retouched image differs from the result, as a coarse grid of cells.

use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use super::retouched_tiles::{RetouchedTiles, row_in};
use super::tile::TILE_SIDE;
use crate::raster::{ImageSize, LinearImage};

/// Side of a cell, in pixels. Divides [`TILE_SIDE`], so each cell lies in one tile.
const CELL_SIDE: u32 = 4;

const _: () = assert!(TILE_SIDE.is_multiple_of(CELL_SIDE));

/// Changes smaller than this share of the result's value can't be seen: erasing leaves
/// rounding errors, and a brush's edge fades to nothing.
const VISIBLE_SHARE: f32 = 0.01;

/// Changes smaller than this can't be seen even in black, in linear light.
const VISIBLE_IN_BLACK: f32 = 0.0005;

/// Which cells of an image are visibly retouched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedCells {
    /// Columns and rows of cells. Those at the right and bottom may reach past the image.
    pub size: ImageSize,
    /// Whether each cell is changed, row by row from the top-left.
    pub changed: Vec<bool>,
}

impl ChangedCells {
    /// Finds where `retouched` differs from `result`, which it belongs to.
    pub(super) fn find(result: &LinearImage, retouched: &RetouchedTiles) -> Self {
        let image_size = result.size();
        let size = ImageSize::new(
            image_size.width.div_ceil(CELL_SIDE),
            image_size.height.div_ceil(CELL_SIDE),
        );
        let found: Vec<usize> = retouched
            .tiles
            .par_iter()
            .filter_map(|(tile, pixels)| Some((tile.area(image_size)?, pixels)))
            .flat_map_iter(|(area, pixels)| {
                let row_len = area.size.row_len() * LinearImage::CHANNELS;
                let rows = pixels.chunks_exact(row_len).zip(0..);
                rows.flat_map(move |(values, row)| {
                    let original = &result.pixels()[row_in(image_size, area, row)];
                    let (values, _) = values.as_chunks::<{ LinearImage::CHANNELS }>();
                    let (original, _) = original.as_chunks::<{ LinearImage::CHANNELS }>();
                    let cell_row = ((area.y + row) / CELL_SIDE) as usize * size.row_len();
                    values
                        .iter()
                        .zip(original)
                        .zip(area.x..)
                        .filter(|((value, original), _)| differs(value, original))
                        .map(move |(_, x)| cell_row + (x / CELL_SIDE) as usize)
                })
            })
            .collect();
        let mut changed = vec![false; size.pixel_count()];
        for cell in found {
            changed[cell] = true;
        }
        Self { size, changed }
    }
}

/// Whether two pixels look different.
fn differs(value: &[f32; LinearImage::CHANNELS], original: &[f32; LinearImage::CHANNELS]) -> bool {
    value.iter().zip(original).any(|(value, original)| {
        (value - original).abs() > original.abs() * VISIBLE_SHARE + VISIBLE_IN_BLACK
    })
}
