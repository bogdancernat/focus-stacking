//! A result being painted on: the untouched result, and what strokes changed.

use std::collections::BTreeSet;
use std::fmt;

use super::active_stroke::ActiveStroke;
use super::brush::Brush;
use super::changed_cells::ChangedCells;
use super::history::History;
use super::retouched_tiles::{RetouchedTiles, copied_area};
use super::stroke::StrokePoint;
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
    /// Starts on `result` with its `earlier` retouches, if it has any. Those can be
    /// erased, but not undone.
    ///
    /// # Panics
    ///
    /// Panics if `earlier` belongs to a result of another size.
    pub fn new(result: LinearImage, earlier: Option<RetouchedTiles>) -> Self {
        let size = result.size();
        let retouched = earlier.unwrap_or_else(|| RetouchedTiles::none(size));
        assert_eq!(retouched.size, size, "retouches of another result");
        Self {
            retouched,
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

    /// What is retouched so far.
    pub fn retouched(&self) -> &RetouchedTiles {
        &self.retouched
    }

    /// Where the image visibly differs from the untouched result.
    pub fn changed_cells(&self) -> ChangedCells {
        ChangedCells::find(&self.result, &self.retouched)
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
        let active = self
            .active
            .get_or_insert_with(|| ActiveStroke::start(brush));
        let changed = active.paint(point, source, &self.result, &mut self.retouched);
        self.changed.extend(changed);
    }

    /// Lifts the brush, ending the stroke being painted, if any. Returns whether that
    /// stroke changed anything.
    pub fn finish_stroke(&mut self) -> bool {
        let Some(stroke) = self.active.take() else {
            return false;
        };
        // A stroke past the image's edge changes nothing, so there is nothing to undo.
        let step = stroke.into_step();
        if step.is_empty() {
            return false;
        }
        self.history.add(step);
        true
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

    /// Brings the whole untouched result back, as one step that can be undone. Does
    /// nothing during a stroke, or without retouches.
    pub fn reset(&mut self) {
        if self.active.is_some() || self.retouched.is_empty() {
            return;
        }
        let tiles = std::mem::take(&mut self.retouched.tiles);
        self.changed.extend(tiles.keys());
        let step = tiles.into_iter().map(|(tile, pixels)| (tile, Some(pixels)));
        self.history.add(step.collect());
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
