//! Carrying over what is known about a folder's files when it is scanned again.

use std::collections::HashMap;
use std::path::Path;

use super::ScannedFolder;
use crate::excluded_frames::{ExcludedFrames, FrameUse};
use crate::selection::Selection;
use crate::stack_moves::StackMoves;

impl ScannedFolder {
    /// Takes over what the user did since `earlier`, an older scan of the same folder:
    /// the frames left out, and the results removed. Returns where its stacks went.
    pub fn carry_over(&mut self, earlier: &Self) -> StackMoves {
        self.carry_exclusions(earlier);
        let moves = StackMoves::between(&earlier.keys, &self.keys);
        // The app follows the results of known stacks itself. One found for them here
        // may have been removed or replaced since.
        self.found_results
            .retain(|found| !moves.was_known(found.stack));
        moves
    }

    /// Where each file is in the library.
    pub fn places(&self) -> HashMap<&Path, Selection> {
        let mut places = HashMap::new();
        for (stack, frames) in self.groups.stacks.iter().enumerate() {
            for (frame, file) in frames.frames.iter().enumerate() {
                places.insert(file.path.as_path(), Selection::StackFrame { stack, frame });
            }
        }
        for (index, file) in self.groups.singles.iter().enumerate() {
            places.insert(file.path.as_path(), Selection::Single(index));
        }
        places
    }

    /// Leaves out the frames left out in `earlier`. A stack of only new files keeps
    /// what its cached result left out.
    fn carry_exclusions(&mut self, earlier: &Self) {
        let mut known_uses: HashMap<&Path, FrameUse> = HashMap::new();
        for (stack, excluded) in earlier.groups.stacks.iter().zip(&earlier.excluded) {
            for (index, frame) in stack.frames.iter().enumerate() {
                known_uses.insert(&frame.path, excluded.frame_use(index));
            }
        }
        for (stack, excluded) in self.groups.stacks.iter().zip(&mut self.excluded) {
            let uses: Vec<Option<&FrameUse>> = stack
                .frames
                .iter()
                .map(|frame| known_uses.get(frame.path.as_path()))
                .collect();
            if uses.iter().all(Option::is_none) {
                continue;
            }
            *excluded = ExcludedFrames::default();
            for (index, frame_use) in uses.into_iter().enumerate() {
                if frame_use == Some(&FrameUse::Excluded) {
                    excluded.set_use(index, FrameUse::Excluded);
                }
            }
        }
    }
}
