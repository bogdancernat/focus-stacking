//! Bottom bar: the GPU in use, stacking progress, the latest error or notice, and the app version.

use eframe::egui;
use egui::{Align, Button, Label, Layout};
use egui_phosphor::regular as icons;
use stack_core::Progress;

use crate::stack_queue::QueuePosition;
use crate::ui::glass::{self, Glass};
use crate::ui::stack_controls;
use crate::ui::theme;
use crate::ui::widgets;

/// Width of the progress bar, in points.
const PROGRESS_WIDTH: f32 = 160.0;

/// Width of the progress bar during Stack All, in points: room for "Stack 3 of 7 · ".
const QUEUE_PROGRESS_WIDTH: f32 = 250.0;

/// Room kept free for the app version at the right end, in points.
const VERSION_WIDTH: f32 = 140.0;

/// What the user asked for in the status bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusAction {
    /// Hide the error.
    DismissError,
}

/// What the status bar reports besides the GPU.
pub struct Status<'a> {
    /// Progress of the running stack, once it has reported any.
    pub progress: Option<Progress>,
    /// Where the running stack stands in its batch, when Stack All is running.
    pub queue: Option<QueuePosition>,
    /// The most recent error.
    pub last_error: Option<&'a str>,
    /// The most recent notice, such as a finished or cancelled stack.
    pub notice: Option<&'a str>,
}

/// Shows the bar. A long error is cut short, with the full text on hover.
pub fn show(
    ui: &mut egui::Ui,
    glass: &mut Glass,
    gpu_name: &str,
    status: &Status<'_>,
) -> Option<StatusAction> {
    let panel =
        egui::Panel::bottom("status_bar").exact_size(glass::outer_size(theme::STATUS_BAR_HEIGHT));
    glass.panel(ui, panel, theme::STATUS_BAR_MARGIN, |ui| {
        ui.horizontal_centered(|ui| {
            ui.label(widgets::icon_and_text(
                icons::GRAPHICS_CARD,
                gpu_name,
                theme::TEXT,
            ));

            if let Some(progress) = status.progress {
                ui.separator();
                let width = match status.queue {
                    Some(_) => QUEUE_PROGRESS_WIDTH,
                    None => PROGRESS_WIDTH,
                };
                ui.scope(|ui| {
                    ui.set_width(width);
                    stack_controls::progress_bar(ui, Some(progress), status.queue);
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
            let action = status.last_error.and_then(|error| error_message(ui, error));

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.weak(format!("{} v{}", stack_core::APP_NAME, stack_core::VERSION));
            });
            action
        })
        .inner
    })
}

/// The error, cut to the room left, and a button that dismisses it.
fn error_message(ui: &mut egui::Ui, error: &str) -> Option<StatusAction> {
    ui.separator();
    let text = widgets::icon_and_text(icons::WARNING_CIRCLE, error, theme::ERROR);
    let room = (ui.available_width() - VERSION_WIDTH).max(0.0);
    ui.scope(|ui| {
        ui.set_max_width(room);
        ui.add(Label::new(text).truncate()).on_hover_text(error);
    });
    let dismiss = Button::new(widgets::icon(icons::X)).frame(false);
    ui.add(dismiss)
        .on_hover_text("Dismiss")
        .clicked()
        .then_some(StatusAction::DismissError)
}
