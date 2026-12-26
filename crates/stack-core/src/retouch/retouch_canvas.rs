//! A result being painted on: the untouched result, and what strokes changed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::Arc;

use rayon::iter::{IntoParallelIterator, ParallelIterator};

use super::brush::Brush;
use super::history::History;
use super::retouched_tiles::{RetouchedTiles, TilePixels, copied_area};
use super::stroke::{Stroke, StrokePoint, StrokeReach};
use super::tile::TileIndex;
use crate::raster::{ImageSize, LinearImage};

/// Where a stroke's pixels come from.
#[derive(Debug, Clone, Copy)]
pub enum StrokeSource<'a> {
    /// A frame lined up with the result.
    Frame(&'a LinearImage),
    /// The untouched result: the stroke erases earlier ones.
    Result,
}

/// A part of the image that changed, to show again.
#[derive(Debug)]
pub struct ChangedArea {
    /// Column of its left-most pixel.
    pub x: u32,
    /// Row of its top pixel.
    pub y: u32,
    /// Its pixels as they are now.
    pub image: LinearImage,
}

/// The stroke being painted, and what it changed.
struct ActiveStroke {
    stroke: Stroke,
    tiles: BTreeMap<TileIndex, TouchedTile>,
}

/// A tile that the stroke being painted touches.
struct TouchedTile {
    /// Its pixels before the stroke, `None` where still the result's.
    earlier: Option<TilePixels>,
    reach: StrokeReach,
}

/// A result being retouched. The result itself never changes: strokes are kept as the
/// tiles they touch.
pub struct RetouchCanvas {
    result: LinearImage,
    retouched: RetouchedTiles,
    active: Option<ActiveStroke>,
    history: History,
    /// Tiles that changed since they were last taken to be shown.
    changed: BTreeSet<TileIndex>,
}

impl RetouchCanvas {
    /// Starts on `result`, not retouched yet.
    pub fn new(result: LinearImage) -> Self {
        Self {
            retouched: RetouchedTiles::none(result.size()),
            result,
            active: None,
            history: History::default(),
            changed: BTreeSet::new(),
        }
    }

    /// Width and height of the result.
    pub fn size(&self) -> ImageSize {
        self.result.size()
    }

    /// Whether a stroke is being painted.
    pub fn is_painting(&self) -> bool {
        self.active.is_some()
    }

    /// Moves the brush to `point`, blending in `source` along the way. Starts a stroke
    /// with `brush` if none is being painted.
    ///
    /// # Panics
    ///
    /// Panics if `source` is a frame of another size, which is a bug in the caller.
    pub fn paint(&mut self, brush: Brush, point: StrokePoint, source: StrokeSource<'_>) {
        let source = match source {
            StrokeSource::Frame(frame) => frame,
            StrokeSource::Result => &self.result,
        };
        let size = self.result.size();
        assert_eq!(source.size(), size, "a frame must be the result's size");
        let active = self.active.get_or_insert_with(|| ActiveStroke {
            stroke: Stroke::new(brush),
            tiles: BTreeMap::new(),
        });
        let Some(segment) = active.stroke.move_to(point) else {
            return;
        };
        let brush = active.stroke.brush;
        let tiles: Vec<(TileIndex, TouchedTile)> = TileIndex::near(&segment, brush, size)
            .into_iter()
            .filter_map(|tile| {
                let touched = match active.tiles.remove(&tile) {
                    Some(touched) => touched,
                    None => TouchedTile {
                        earlier: self.retouched.tiles.get(&tile).cloned(),
                        reach: StrokeReach::none(tile.area(size)?),
                    },
                };
                Some((tile, touched))
            })
            .collect();
        // Each tile is made again from before the stroke with all of the stroke, so parts
        // it passes twice are covered no more than others.
        let result = &self.result;
        let painted: Vec<_> = tiles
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
        for (tile, touched, pixels) in painted {
            active.tiles.insert(tile, touched);
            self.retouched.tiles.insert(tile, pixels);
            self.changed.insert(tile);
        }
    }

    /// Lifts the brush, ending the stroke being painted, if any.
    pub fn finish_stroke(&mut self) {
        let Some(stroke) = self.active.take() else {
            return;
        };
        // A stroke past the image's edge changes nothing, so there is nothing to undo.
        if !stroke.tiles.is_empty() {
            let before = stroke.tiles.into_iter();
            self.history.add(
                before
                    .map(|(tile, touched)| (tile, touched.earlier))
                    .collect(),
            );
        }
    }

    /// Takes the last stroke back. Does nothing during a stroke, or without one to undo.
    pub fn undo(&mut self) {
        if self.active.is_none() {
            let changed = self.history.undo(&mut self.retouched);
            self.changed.extend(changed);
        }
    }

    /// Paints the last undone stroke again. Does nothing during a stroke, or without one
    /// to redo.
    pub fn redo(&mut self) {
        if self.active.is_none() {
            let changed = self.history.redo(&mut self.retouched);
            self.changed.extend(changed);
        }
    }

    /// Whether there is a stroke to undo.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Whether there is an undone stroke to redo.
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// The areas that changed since this was last called.
    pub fn take_changes(&mut self) -> Vec<ChangedArea> {
        let size = self.result.size();
        std::mem::take(&mut self.changed)
            .into_iter()
            .filter_map(|tile| {
                let area = tile.area(size)?;
                // One tile, copied to be converted for display.
                let pixels = match self.retouched.tiles.get(&tile) {
                    Some(pixels) => pixels.to_vec(),
                    None => copied_area(&self.result, area),
                };
                let image = LinearImage::from_pixels(area.size, pixels).ok()?;
                Some(ChangedArea {
                    x: area.x,
                    y: area.y,
                    image,
                })
            })
            .collect()
    }
}

// Hand-written so debug output never dumps pixel values.
impl fmt::Debug for RetouchCanvas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RetouchCanvas")
            .field("result", &self.result)
            .field("retouched", &self.retouched)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
