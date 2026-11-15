//! Bottom bar: the GPU in use, stacking progress, the latest error or notice, and the app version.

use eframe::egui;
use egui::{Align, Layout};
use egui_phosphor::regular as icons;
use stack_core::Progress;

use crate::ui::stack_controls;
use crate::ui::theme;
use crate::ui::widgets;

/// Width of the progress bar, in points.
const PROGRESS_WIDTH: f32 = 160.0;

/// What the status bar reports besides the GPU.
pub struct Status<'a> {
    /// Progress of the running stack, once it has reported any.
    pub progress: Option<Progress>,
    /// The most recent error.
    pub last_error: Option<&'a str>,
    /// The most recent notice, such as a finished or cancelled stack.
    pub notice: Option<&'a str>,
}

pub fn show(ui: &mut egui::Ui, gpu_name: &str, status: &Status<'_>) {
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

                if let Some(progress) = status.progress {
                    ui.separator();
                    ui.scope(|ui| {
                        ui.set_width(PROGRESS_WIDTH);
                        stack_controls::progress_bar(ui, Some(progress));
                    });
                }
                if let Some(notice) = status.notice {
                    ui.separator();
                    ui.label(widgets::icon_and_text(
                        icons::INFO,
                        notice,
                        theme::TEXT_WEAK,
                    ));
                }
                if let Some(error) = status.last_error {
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
