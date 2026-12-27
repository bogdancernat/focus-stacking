//! The frames of a stack that the user left out of stacking.

use std::collections::BTreeSet;

use stack_core::FocusStack;

use crate::selected_entries::SelectedEntries;

/// Fewest frames a stack can be stacked from.
pub const MIN_STACKED_FRAMES: usize = 2;

/// Whether a frame takes part in stacking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameUse {
    Included,
    Excluded,
}

/// The frames of one stack left out of stacking, by index into its frames.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExcludedFrames(BTreeSet<usize>);

impl ExcludedFrames {
    /// The frames of a `frame_count`-frame stack that are missing from `stacked`,
    /// which is sorted, e.g. the frames a cached result was made without.
    pub fn all_but(stacked: &[usize], frame_count: usize) -> Self {
        let excluded = (0..frame_count).filter(|frame| stacked.binary_search(frame).is_err());
        Self(excluded.collect())
    }

    /// Whether the frame at `frame` takes part in stacking.
    pub fn frame_use(&self, frame: usize) -> FrameUse {
        if self.0.contains(&frame) {
            FrameUse::Excluded
        } else {
            FrameUse::Included
        }
    }

    /// Leaves the frame at `frame` out, or puts it back, as `frame_use` says.
    pub fn set_use(&mut self, frame: usize, frame_use: FrameUse) {
        match frame_use {
            FrameUse::Included => self.0.remove(&frame),
            FrameUse::Excluded => self.0.insert(frame),
        };
    }

    /// The use that switches `frames` together: leaves them all out if any is in, else
    /// puts them all back.
    pub fn switched_use(&self, frames: &SelectedEntries) -> FrameUse {
        if frames
            .iter()
            .any(|frame| self.frame_use(frame) == FrameUse::Included)
        {
            FrameUse::Excluded
        } else {
            FrameUse::Included
        }
    }

    /// The frames of a `frame_count`-frame stack that are left in, by index, in shot order.
    pub fn included(&self, frame_count: usize) -> Vec<usize> {
        (0..frame_count)
            .filter(|&frame| self.frame_use(frame) == FrameUse::Included)
            .collect()
    }

    /// How many frames of a `frame_count`-frame stack are left in.
    pub fn included_count(&self, frame_count: usize) -> usize {
        frame_count.saturating_sub(self.0.len())
    }
}

/// The frames of `stack` at `indices`, as a stack of their own. Indices past its end
/// are skipped.
pub fn subset(stack: &FocusStack, indices: &[usize]) -> FocusStack {
    // A frame is a path and its capture info, so copying a few dozen is cheap.
    let frames = indices
        .iter()
        .filter_map(|&index| stack.frames.get(index).cloned())
        .collect();
    FocusStack { frames }
}
