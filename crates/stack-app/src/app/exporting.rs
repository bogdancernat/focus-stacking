//! Exporting the selected stack's result from the app.

use eframe::egui;

use super::StackerApp;
use crate::display_text::display_name;
use crate::export::Export;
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
        let Some(result) = self.selected_result() else {
            return;
        };
        let mut dialog = rfd::FileDialog::new()
            .set_title("Export 16-bit TIFF")
            .set_file_name(&result.file_name)
            .add_filter("16-bit TIFF", &["tif", "tiff"]);
        if let Some(folder) = &self.folder {
            dialog = dialog.set_directory(&folder.path);
        }
        // The native dialog is modal, so blocking this frame until it closes is fine.
        let Some(path) = dialog.save_file() else {
            return;
        };
        // Shared with the export thread, not copied: the image takes hundreds of megabytes.
        let image = result.image.clone();
        match Export::start(image, path, egui_ctx) {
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
