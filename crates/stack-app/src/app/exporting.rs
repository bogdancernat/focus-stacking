//! Exporting the selected stack's result from the app.

use eframe::egui;

use super::StackerApp;
use crate::display_text::display_name;
use crate::excluded_frames;
use crate::export::Export;
use crate::export_name::export_file_name;
use crate::ui::inspector::ExportButton;

impl StackerApp {
    /// What the Export button can do, given the selected stack's result.
    pub(super) fn export_button(&self) -> ExportButton {
        if self.export.is_some() {
            return ExportButton::Saving;
        }
        match self.selected_result() {
            Some(_) => ExportButton::Ready,
            None => ExportButton::Unavailable("Stack the selected stack to export its result"),
        }
    }

    /// Asks where to save the selected stack's result, then writes it in the background.
    pub(super) fn start_export(&mut self, egui_ctx: &egui::Context) {
        let (Some(result), Some(folder)) = (self.selected_result(), &self.folder) else {
            return;
        };
        let Some((frames, _)) = folder.selected_stack() else {
            return;
        };
        let name = self
            .selected_stack()
            .and_then(|stack| self.stack_name(stack));
        let dialog = rfd::FileDialog::new()
            .set_title("Export 16-bit TIFF")
            .set_file_name(export_file_name(frames, name))
            .set_directory(&folder.path)
            .add_filter("16-bit TIFF", &["tif", "tiff"]);
        // The native dialog is modal, so blocking this frame until it closes is fine.
        let Some(path) = dialog.save_file() else {
            return;
        };
        let stored = result.stored.clone();
        // The metadata comes from the reference frame of the frames that were stacked.
        let stacked = excluded_frames::subset(frames, &result.stacked_frames);
        // Capture info is a few short strings, so cloning it for the export thread is cheap.
        let capture = stacked.reference_frame().map(|frame| frame.info.clone());
        match Export::start(stored, self.cache.clone(), capture, path, egui_ctx) {
            Ok(export) => {
                self.show_notice(format!("Saving {}…", display_name(&export.path)));
                self.export = Some(export);
            }
            Err(error) => self.show_error(&error),
        }
    }

    /// Reports the export's outcome once the file is written.
    pub(super) fn poll_export(&mut self) {
        let Some(export) = &mut self.export else {
            return;
        };
        let Some(result) = export.poll() else {
            return;
        };
        let name = display_name(&export.path).into_owned();
        self.export = None;
        match result {
            Ok(()) => self.show_notice(format!("Saved {name}")),
            Err(error) => self.show_error(&error),
        }
    }
}
