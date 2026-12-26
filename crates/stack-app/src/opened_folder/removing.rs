//! Forgetting deleted stacks and single images of the opened folder.

use eframe::egui;

use super::OpenedFolder;
use crate::frame_preview::FramePreview;
use crate::selected_entries::SelectedEntries;
use crate::selection::Selection;
use crate::stack_moves::StackMoves;

impl OpenedFolder {
    /// Forgets the stacks at `removed`, e.g. after their files were moved to the Trash.
    /// Returns where the others went.
    ///
    /// If the shown one is among them, another selected stack is shown instead, or the
    /// one that takes its place in the list.
    pub fn remove_stacks(
        &mut self,
        removed: &SelectedEntries,
        egui_ctx: &egui::Context,
    ) -> Option<StackMoves> {
        let shown = self.shown_stack();
        let scanned = self.scanned_mut()?;
        let moves = StackMoves::after_removal(scanned.groups.stacks.len(), removed);
        // From the last one up, so the indices of those still to go stay right.
        let mut last_first: Vec<usize> = removed.iter().collect();
        last_first.reverse();
        for index in last_first {
            scanned.remove_stack(index);
        }
        let remaining = scanned.groups.stacks.len();
        // A rescan under way may still list the files, and would bring them back.
        self.watch = None;
        self.selected_stacks = self.selected_stacks.without(removed);

        let Some(shown) = shown else {
            return Some(moves);
        };
        if let Some(shifted) = moves.new_index(shown) {
            if let Some(Selection::StackFrame { stack, .. }) = &mut self.selection {
                *stack = shifted;
            }
            return Some(moves);
        }
        self.show_nothing();
        let place = removed.place_left_by(shown);
        if let Some(stack) = self.selected_stacks.nearest(place) {
            self.show(Selection::StackFrame { stack, frame: 0 }, egui_ctx);
        } else if let Some(last) = remaining.checked_sub(1) {
            self.select_stack(place.min(last), egui_ctx);
        }
        Some(moves)
    }

    /// Forgets the single images at `removed`, e.g. after they were moved to the Trash.
    ///
    /// If the shown one is among them, another selected image is shown instead, or the
    /// one that takes its place in the list.
    pub fn remove_singles(&mut self, removed: &SelectedEntries, egui_ctx: &egui::Context) {
        let shown = self.shown_single();
        let Some(scanned) = self.scanned_mut() else {
            return;
        };
        let mut index = 0;
        scanned.groups.singles.retain(|_| {
            let keep = !removed.contains(index);
            index += 1;
            keep
        });
        let remaining = scanned.groups.singles.len();
        // A rescan under way may still list the files, and would bring them back.
        self.watch = None;
        self.selected_singles = self.selected_singles.without(removed);

        let Some(shown) = shown else {
            return;
        };
        let place = removed.place_left_by(shown);
        if !removed.contains(shown) {
            self.selection = Some(Selection::Single(place));
            return;
        }
        self.show_nothing();
        if let Some(selected) = self.selected_singles.nearest(place) {
            self.show(Selection::Single(selected), egui_ctx);
        } else if let Some(last) = remaining.checked_sub(1) {
            self.select_single(place.min(last), egui_ctx);
        }
    }

    /// Clears the viewer, rather than showing a file that is gone.
    fn show_nothing(&mut self) {
        self.selection = None;
        self.preview = FramePreview::new();
    }
}
