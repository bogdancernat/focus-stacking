//! Right panel: stacking options and the "Stack" button.
//!
//! M5 will wire these controls to the stacking pipeline.

use eframe::egui;

pub fn show(ui: &mut egui::Ui) {
    egui::Panel::right("settings")
        .resizable(true)
        .default_size(240.0)
        .show(ui, |ui| {
            ui.heading("Settings");
            ui.separator();
            ui.label("Stacking options will appear here.");
        });
}
