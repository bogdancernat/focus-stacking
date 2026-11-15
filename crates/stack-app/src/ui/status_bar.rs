//! Bottom bar: the GPU in use, the latest error and the app version.

use eframe::egui;
use egui::{Align, Layout};
use egui_phosphor::regular as icons;

use crate::ui::theme;
use crate::ui::widgets;

pub fn show(ui: &mut egui::Ui, gpu_name: &str, last_error: Option<&str>) {
    egui::Panel::bottom("status_bar")
        .exact_size(theme::STATUS_BAR_HEIGHT)
        .frame(theme::bar_frame())
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(widgets::icon_and_text(
                    icons::GRAPHICS_CARD,
                    gpu_name,
                    theme::TEXT,
                ));

                if let Some(error) = last_error {
                    ui.separator();
                    ui.label(widgets::icon_and_text(
                        icons::WARNING_CIRCLE,
                        error,
                        theme::ERROR,
                    ));
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.weak(format!("{} v{}", stack_core::APP_NAME, stack_core::VERSION));
                });
            });
        });
}
