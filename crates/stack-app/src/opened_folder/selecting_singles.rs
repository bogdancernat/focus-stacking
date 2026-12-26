//! Selecting single images in the opened folder, one or several, and forgetting
//! deleted ones.

use std::path::Path;

use eframe::egui;

use super::{FolderContents, OpenedFolder};
use crate::frame_preview::FramePreview;
use crate::selected_entries::{EntryClick, SelectedEntries};
use crate::selection::{Selection, index_after_removal};

impl OpenedFolder {
    /// Changes the selected single images as a click on the one at `index` asks.
    pub fn click_single(&mut self, index: usize, click: EntryClick, egui_ctx: &egui::Context) {
        // With a stack shown, there is no image to add to or to start a range from.
        let Some(shown) = self.shown_single() else {
            self.select_single(index, egui_ctx);
            return;
        };
        match click {
            EntryClick::Only => self.select_single(index, egui_ctx),
            EntryClick::Toggle => self.toggle_single(index, shown, egui_ctx),
            // The shown image stays, as the start of the next Shift-click's range.
            EntryClick::Range => self.selected_singles = SelectedEntries::range(shown, index),
        }
    }

    /// Selects only the single image at `index` and shows it.
    pub fn select_single(&mut self, index: usize, egui_ctx: &egui::Context) {
        self.selected_stacks = SelectedEntries::default();
        self.selected_singles = SelectedEntries::only(index);
        self.show(Selection::Single(index), egui_ctx);
    }

    /// Selects every single image, once one is shown.
    pub fn select_all_singles(&mut self) {
        let Some(scanned) = self.scanned() else {
            return;
        };
        let count = scanned.groups.singles.len();
        if self.shown_single().is_some() {
            self.selected_singles = (0..count).collect();
        }
    }

    /// The index of the shown single image, if one is shown.
    pub fn shown_single(&self) -> Option<usize> {
        match self.selection? {
            Selection::Single(index) => Some(index),
            Selection::StackFrame { .. } => None,
        }
    }

    /// Keeps the pile of prints and their images in step with the selected single images.
    /// The pile is empty unless several are selected. Call once per frame.
    pub(super) fn follow_pile(&mut self, egui_ctx: &egui::Context) {
        // Matched on the field, not through `scanned()`, so `pile` can be borrowed too.
        if let FolderContents::Scanned(scanned) = &self.contents
            && self.selected_singles.is_several()
            && let Some(Selection::Single(shown)) = self.selection
            && let Some(shown) = scanned.groups.singles.get(shown)
        {
            let selected: Vec<&Path> = self
                .selected_singles
                .iter()
                .filter_map(|index| scanned.groups.singles.get(index))
                .map(|frame| frame.path.as_path())
                .collect();
            let now = egui_ctx.input(|input| input.time);
            self.pile.follow(&selected, &shown.path, now);
        } else {
            self.pile.clear();
        }
        let prints = self.pile.prints();
        self.pile_images
            .keep_only(|path| prints.iter().any(|print| print.path == path));
        self.pile_images
            .request(prints.iter().map(|print| print.path.as_path()), egui_ctx);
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
        // From the last one up, so the indices of those still to go stay right.
        let mut last_first: Vec<usize> = removed.iter().collect();
        last_first.reverse();
        for &index in &last_first {
            self.selected_singles = self.selected_singles.after_removal(index);
        }

        let Some(shown) = shown else {
            return;
        };
        let shifted = last_first
            .iter()
            .try_fold(shown, |shown, &index| index_after_removal(shown, index));
        if let Some(shifted) = shifted {
            self.selection = Some(Selection::Single(shifted));
            return;
        }
        // Show nothing rather than a file that is gone.
        self.selection = None;
        self.preview = FramePreview::new();
        // Where the image after the shown one has moved up to.
        let place = shown - removed.iter().filter(|&index| index < shown).count();
        if let Some(selected) = self.selected_singles.nearest(place) {
            self.show(Selection::Single(selected), egui_ctx);
        } else if let Some(last) = remaining.checked_sub(1) {
            self.select_single(place.min(last), egui_ctx);
        }
    }

    /// Adds the image at `index` to the selection and shows it, or takes it out. The
    /// last selected image stays selected.
    fn toggle_single(&mut self, index: usize, shown: usize, egui_ctx: &egui::Context) {
        if !self.selected_singles.contains(index) {
            self.selected_singles.insert(index);
            self.show(Selection::Single(index), egui_ctx);
            return;
        }
        if !self.selected_singles.is_several() {
            return;
        }
        self.selected_singles.remove(index);
        // The shown image stays a selected one, so it matches the highlight.
        if shown == index
            && let Some(nearest) = self.selected_singles.nearest(index)
        {
            self.show(Selection::Single(nearest), egui_ctx);
        }
    }
}
