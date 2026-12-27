//! Selecting frames of the shown stack, one or several.

use eframe::egui;

use super::OpenedFolder;
use crate::selected_entries::{EntryClick, SelectedEntries};
use crate::selection::Selection;

impl OpenedFolder {
    /// Changes the selected frames of the shown stack as a click on the one at `frame` asks.
    pub fn click_frame(&mut self, frame: usize, click: EntryClick, egui_ctx: &egui::Context) {
        let Some(Selection::StackFrame { frame: shown, .. }) = self.selection else {
            return;
        };
        match click {
            EntryClick::Only => self.select_frame(frame, egui_ctx),
            EntryClick::Toggle => self.toggle_frame(frame, shown, egui_ctx),
            // The shown frame stays, as the start of the next Shift-click's range.
            EntryClick::Range => self.selected_frames = SelectedEntries::range(shown, frame),
        }
    }

    /// Selects only the frame at `frame` of the shown stack and shows it.
    pub fn select_frame(&mut self, frame: usize, egui_ctx: &egui::Context) {
        let Some(Selection::StackFrame { stack, .. }) = self.selection else {
            return;
        };
        self.select(Selection::StackFrame { stack, frame }, egui_ctx);
    }

    /// Adds the frame at `frame` to the selection and shows it, or takes it out. The
    /// last selected frame stays selected.
    fn toggle_frame(&mut self, frame: usize, shown: usize, egui_ctx: &egui::Context) {
        // Taken, because showing a frame selects only that one.
        let mut selected = std::mem::take(&mut self.selected_frames);
        if !selected.contains(frame) {
            selected.insert(frame);
            self.select_frame(frame, egui_ctx);
        } else if selected.is_several() {
            selected.remove(frame);
            // The shown frame stays a selected one, so it matches the highlight.
            if shown == frame
                && let Some(nearest) = selected.nearest(frame)
            {
                self.select_frame(nearest, egui_ctx);
            }
        }
        self.selected_frames = selected;
    }
}
