//! Undoing and redoing strokes, as the tiles each one changed.

use std::collections::{BTreeMap, VecDeque};

use super::retouched_tiles::{RetouchedTiles, TilePixels};
use super::tile::TileIndex;

/// How many strokes can be undone. Each keeps the tiles it changed, usually a few
/// megabytes.
const MAX_STEPS: usize = 100;

/// The tiles one stroke changed, as they are on the other side of it: before it while it
/// can be undone, after it while it can be redone. `None` stands for the result's own.
pub(super) type Step = BTreeMap<TileIndex, Option<TilePixels>>;

/// The strokes that can be undone and redone.
#[derive(Default)]
pub(super) struct History {
    undo: VecDeque<Step>,
    redo: Vec<Step>,
}

impl History {
    /// Adds a finished stroke, given the tiles it changed as they were before it. What
    /// was undone before can't be redone any more.
    pub(super) fn add(&mut self, step: Step) {
        self.redo.clear();
        self.undo.push_back(step);
        if self.undo.len() > MAX_STEPS {
            self.undo.pop_front();
        }
    }

    /// Takes the last stroke back from `retouched`. Returns the tiles this changed.
    pub(super) fn undo(&mut self, retouched: &mut RetouchedTiles) -> Vec<TileIndex> {
        let Some(step) = self.undo.pop_back() else {
            return Vec::new();
        };
        let step = swap(step, retouched);
        let changed = step.keys().copied().collect();
        self.redo.push(step);
        changed
    }

    /// Paints the last undone stroke onto `retouched` again. Returns the tiles this changed.
    pub(super) fn redo(&mut self, retouched: &mut RetouchedTiles) -> Vec<TileIndex> {
        let Some(step) = self.redo.pop() else {
            return Vec::new();
        };
        let step = swap(step, retouched);
        let changed = step.keys().copied().collect();
        self.undo.push_back(step);
        changed
    }

    pub(super) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub(super) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

/// Puts the tiles of `step` into `retouched`. Returns the step back the other way.
fn swap(step: Step, retouched: &mut RetouchedTiles) -> Step {
    step.into_iter()
        .map(|(tile, pixels)| {
            let replaced = match pixels {
                Some(pixels) => retouched.tiles.insert(tile, pixels),
                None => retouched.tiles.remove(&tile),
            };
            (tile, replaced)
        })
        .collect()
}
