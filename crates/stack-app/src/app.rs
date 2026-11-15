//! Top-level application state and the per-frame UI entry point.

use eframe::egui;

use crate::ui;

/// Everything the GUI needs to remember between frames.
pub struct StackerApp {
    /// Name of the GPU in use, shown in the status bar.
    gpu_name: String,
}

impl StackerApp {
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        let gpu_name = describe_gpu(creation_context);
        tracing::info!("Using GPU: {gpu_name}");

        Self { gpu_name }
    }
}

impl eframe::App for StackerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui::status_bar::show(ui, &self.gpu_name);
        ui::file_list::show(ui);
        ui::settings::show(ui);
        ui::preview::show(ui);
    }
}

/// Returns a short description such as "Apple M1 Max (Metal)".
fn describe_gpu(creation_context: &eframe::CreationContext<'_>) -> String {
    let Some(render_state) = &creation_context.wgpu_render_state else {
        return "No GPU renderer".to_owned();
    };

    let info = render_state.adapter.get_info();
    format!("{} ({:?})", info.name, info.backend)
}
