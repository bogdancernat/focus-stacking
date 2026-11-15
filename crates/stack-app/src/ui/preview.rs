//! Central area: preview of a single frame or the stacked result.

use eframe::egui;

pub fn show(ui: &mut egui::Ui) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.centered_and_justified(|ui| {
            ui.label("Open a folder of .ORF files to begin.");
        });
    });
}
