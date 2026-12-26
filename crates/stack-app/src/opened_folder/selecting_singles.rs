//! Selecting single images in the opened folder, one or several.

use eframe::egui;

use super::OpenedFolder;
use crate::selected_entries::{EntryClick, SelectedEntries};
use crate::selection::Selection;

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
