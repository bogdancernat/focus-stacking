//! Bottom bar: the GPU in use, stacking progress, the latest error or notice, and the
//! app version, all in small, quiet text.

use eframe::egui;
use egui::text::LayoutJob;
use egui::{Align, Button, Color32, Frame, Label, Layout, Margin, RichText};
use egui_phosphor::regular as icons;
use stack_core::Progress;

use crate::stack_queue::QueuePosition;
use crate::ui::glass::{self, Glass};
use crate::ui::progress_line;
use crate::ui::theme;
use crate::ui::widgets;

/// Length of the progress line, in points.
const PROGRESS_WIDTH: f32 = 120.0;

/// Room kept free for the app version at the right end, in points.
const VERSION_WIDTH: f32 = 140.0;

/// Space inside the wash behind an error.
const ERROR_MARGIN: Margin = Margin::symmetric(8, 2);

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
            let gpu = icon_and_small_text(icons::GRAPHICS_CARD, gpu_name, theme::TEXT_WEAK);
            ui.label(gpu).on_hover_text("The GPU that stacks");

            if let Some(progress) = status.progress {
                widgets::bar_divider(ui);
                progress_report(ui, progress, status.queue);
            }
            if let Some(notice) = status.notice {
                widgets::bar_divider(ui);
                ui.label(icon_and_small_text(icons::INFO, notice, theme::TEXT));
            }
            let action = status.last_error.and_then(|error| error_message(ui, error));

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let version = format!("{} v{}", stack_core::APP_NAME, stack_core::VERSION);
                ui.label(RichText::new(version).small().color(theme::TEXT_WEAK));
            });
            action
        })
        .inner
    })
}

/// What the running stack is doing, and a line showing how far along it is.
fn progress_report(ui: &mut egui::Ui, progress: Progress, queue: Option<QueuePosition>) {
    let label = progress_line::label(Some(progress), queue);
    ui.label(RichText::new(label).small().color(theme::TEXT));
    progress_line::show(ui, progress.fraction(), PROGRESS_WIDTH);
    let percent = progress_line::percent(Some(progress));
    ui.label(RichText::new(percent).small().color(theme::TEXT_WEAK));
}

/// The error on a red wash, cut to the room left, with a button that dismisses it.
fn error_message(ui: &mut egui::Ui, error: &str) -> Option<StatusAction> {
    widgets::bar_divider(ui);
    let room = (ui.available_width() - VERSION_WIDTH).max(0.0);
    let wash = Frame::new()
        .fill(theme::ERROR_FILL)
        .corner_radius(theme::ROW_CORNER_RADIUS)
        .inner_margin(ERROR_MARGIN);
    let inner = wash.show(ui, |ui| {
        ui.set_max_width(room);
        ui.horizontal(|ui| {
            let text = icon_and_small_text(icons::WARNING_CIRCLE, error, theme::ERROR);
            ui.add(Label::new(text).truncate()).on_hover_text(error);
            let dismiss = Button::new(widgets::icon(icons::X).color(theme::ERROR)).frame(false);
            ui.add(dismiss)
                .on_hover_text("Dismiss")
                .clicked()
                .then_some(StatusAction::DismissError)
        })
        .inner
    });
    inner.inner
}

/// An icon followed by small text, both in `color`.
fn icon_and_small_text(glyph: &str, text: &str, color: Color32) -> LayoutJob {
    widgets::icon_and_text_sized(glyph, text, color, theme::SMALL_SIZE)
}
