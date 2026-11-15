//! Bottom bar showing app version and which GPU is in use.

use eframe::egui;

pub fn show(ui: &mut egui::Ui, gpu_name: &str) {
    egui::Panel::bottom("status_bar").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(format!("{} v{}", stack_core::APP_NAME, stack_core::VERSION));
            ui.separator();
            ui.label(format!("GPU: {gpu_name}"));
        });
    });
}
