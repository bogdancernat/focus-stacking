//! Bottom bar showing the app version, the GPU in use and the latest error.

use eframe::egui;

pub fn show(ui: &mut egui::Ui, gpu_name: &str, last_error: Option<&str>) {
    egui::Panel::bottom("status_bar").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(format!("{} v{}", stack_core::APP_NAME, stack_core::VERSION));
            ui.separator();
            ui.label(format!("GPU: {gpu_name}"));

            if let Some(error) = last_error {
                ui.separator();
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
        });
    });
}
