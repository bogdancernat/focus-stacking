//! The filmstrip: what it shows of the selected stack, and acting on its clicks.

use eframe::egui;

use super::StackerApp;
use crate::ui::filmstrip::{FilmstripAction, Strip};
use crate::view_mode::ViewMode;

impl StackerApp {
    /// The selected stack's frames for the filmstrip, if a stack is selected.
    pub(super) fn filmstrip(&self) -> Option<Strip<'_>> {
        let index = self.selected_stack()?;
        let folder = self.folder.as_ref()?;
        let (stack, shown_frame) = folder.selected_stack()?;
        Some(Strip {
            stack,
            shown_frame,
            excluded: folder.scanned()?.excluded(index)?,
            thumbnails: &folder.thumbnails,
        })
    }

    pub(super) fn handle_filmstrip_action(
        &mut self,
        action: FilmstripAction,
        egui_ctx: &egui::Context,
    ) {
        let stack = self.selected_stack();
        let (Some(folder), Some(stack)) = (&mut self.folder, stack) else {
            return;
        };
        match action {
            FilmstripAction::Show(frame) => {
                folder.select_frame(frame, egui_ctx);
                // Picking a frame means looking at frames.
                self.view = ViewMode::Frame;
            }
            FilmstripAction::ToggleExcluded(frame) => {
                if let Some(scanned) = folder.scanned_mut() {
                    scanned.toggle_excluded(stack, frame);
                }
            }
        }
    }
}
