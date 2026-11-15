//! Left panel: the frames of the current stack.
//!
//! M1 will add folder picking and a thumbnail grid here.

use eframe::egui;

pub fn show(ui: &mut egui::Ui) {
    egui::Panel::left("file_list")
        .resizable(true)
        .default_size(260.0)
        .show(ui, |ui| {
            ui.heading("Frames");
            ui.separator();
            ui.label("No folder opened yet.");
        });
}
