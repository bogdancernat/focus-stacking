//! The stroke being painted: the tiles it touches, as they were before it.

use std::collections::BTreeMap;
use std::sync::Arc;

use rayon::iter::{IntoParallelIterator, ParallelIterator};

use super::brush::Brush;
use super::history::Step;
use super::retouched_tiles::{RetouchedTiles, TilePixels, copied_area};
use super::stroke::{Stroke, StrokePoint, StrokeReach};
use super::tile::TileIndex;
use crate::raster::LinearImage;

/// The stroke being painted, and what it changed.
pub(super) struct ActiveStroke {
    stroke: Stroke,
    tiles: BTreeMap<TileIndex, TouchedTile>,
}

/// A tile that the stroke touches.
struct TouchedTile {
    /// Its pixels before the stroke, `None` where still the result's.
    earlier: Option<TilePixels>,
    reach: StrokeReach,
}

impl ActiveStroke {
    /// A stroke of `brush` that hasn't touched anything yet.
    pub(super) fn start(brush: Brush) -> Self {
        Self {
            stroke: Stroke::new(brush),
            tiles: BTreeMap::new(),
        }
    }

    /// Moves the brush to `point`, blending `source` into the `retouched` parts of
    /// `result`. Returns the tiles this changed.
    pub(super) fn paint(
        &mut self,
        point: StrokePoint,
        source: &LinearImage,
        result: &LinearImage,
        retouched: &mut RetouchedTiles,
    ) -> Vec<TileIndex> {
        let Some(segment) = self.stroke.move_to(point) else {
            return Vec::new();
        };
        let (brush, size) = (self.stroke.brush, result.size());
        let near: Vec<(TileIndex, TouchedTile)> = TileIndex::near(&segment, brush, size)
            .into_iter()
            .filter_map(|tile| {
                let touched = match self.tiles.remove(&tile) {
                    Some(touched) => touched,
                    None => TouchedTile {
                        earlier: retouched.tiles.get(&tile).cloned(),
                        reach: StrokeReach::none(tile.area(size)?),
                    },
                };
                Some((tile, touched))
            })
            .collect();
        // Each tile is made again from before the stroke with all of the stroke, so parts
        // it passes twice are covered no more than others.
        let painted: Vec<_> = near
            .into_par_iter()
            .filter_map(|(tile, mut touched)| {
                touched.reach.add(&segment);
                // One tile, 256 KB at most, copied so the earlier one stays for undo.
                let mut pixels = match &touched.earlier {
                    Some(earlier) => earlier.to_vec(),
                    None => copied_area(result, tile.area(size)?),
                };
                let covered = touched.reach.blend(brush, source, &mut pixels);
                covered.then(|| (tile, touched, Arc::new(pixels)))
            })
            .collect();
        let mut changed = Vec::with_capacity(painted.len());
        for (tile, touched, pixels) in painted {
            self.tiles.insert(tile, touched);
            retouched.tiles.insert(tile, pixels);
            changed.push(tile);
        }
        changed
    }

    /// The tiles the stroke changed, as they were before it, to undo it with.
    pub(super) fn into_step(self) -> Step {
        self.tiles
            .into_iter()
            .map(|(tile, touched)| (tile, touched.earlier))
            .collect()
    }
}
