//! The inspector footer while a stack runs: its progress, and the Cancel button.

use eframe::egui;
use egui::{Align, Button, Key, KeyboardShortcut, Label, Layout, Modifiers, RichText, Vec2};
use egui_phosphor::regular as icons;
use stack_core::Progress;

use crate::stack_queue::QueuePosition;
use crate::ui::progress_line;
use crate::ui::theme;
use crate::ui::widgets;

/// Stops the running stack.
const CANCEL_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Escape);

/// Height of the line saying what the running stack is doing.
const PROGRESS_TEXT_HEIGHT: f32 = 16.0;
/// Space between that line and the progress line under it.
const PROGRESS_GAP: f32 = 6.0;
/// Space between the progress line and the Cancel button.
const BUTTON_GAP: f32 = 12.0;

/// How tall the controls are, for the footer they are pinned in.
pub const HEIGHT: f32 = PROGRESS_TEXT_HEIGHT
    + PROGRESS_GAP
    + progress_line::LINE_HEIGHT
    + BUTTON_GAP
    + theme::PRIMARY_BUTTON_HEIGHT;

/// A stack being stacked.
pub struct RunningStack {
    pub progress: Option<Progress>,
    /// Where the stack stands in its batch, when several are stacked.
    pub queue: Option<QueuePosition>,
    /// The user asked to stop, and the job is finishing its current frame.
    pub cancelling: bool,
}

/// Shows the controls, exactly [`HEIGHT`] tall. Returns whether the user asked to cancel.
pub fn show(ui: &mut egui::Ui, run: &RunningStack) -> bool {
    // The gaps are set here, so the height matches `HEIGHT`.
    ui.spacing_mut().item_spacing.y = 0.0;
    progress_text(ui, run.progress, run.queue);
    ui.add_space(PROGRESS_GAP);
    progress_line::show(
        ui,
        progress_line::fraction(run.progress),
        ui.available_width(),
    );
    ui.add_space(BUTTON_GAP);
    cancel_button(ui, run)
}

/// What the run is doing on the left, and how far along it is on the right.
fn progress_text(ui: &mut egui::Ui, progress: Option<Progress>, queue: Option<QueuePosition>) {
    let size = Vec2::new(ui.available_width(), PROGRESS_TEXT_HEIGHT);
    let text_weak = theme::palette(ui.ctx()).text_weak;
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        let percent = progress_line::percent(progress);
        ui.label(RichText::new(percent).small().color(text_weak));
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let label = RichText::new(progress_line::label(progress, queue)).small();
            ui.add(Label::new(label).truncate());
        });
    });
}

fn cancel_button(ui: &mut egui::Ui, run: &RunningStack) -> bool {
    let size = Vec2::new(ui.available_width(), theme::PRIMARY_BUTTON_HEIGHT);
    let button = |label| {
        Button::new((widgets::icon(icons::X), label))
            .min_size(size)
            .corner_radius(theme::ROW_CORNER_RADIUS)
    };
    if run.cancelling {
        ui.add_enabled(false, button("Cancelling…"));
        return false;
    }
    let shortcut = ui.input_mut(|input| input.consume_shortcut(&CANCEL_SHORTCUT));
    let hint = match run.queue {
        Some(_) => {
            "Stop after the frame being stacked, and skip the stacks still waiting. \
            The stacks already done keep their results. (Esc)"
        }
        None => "Stop after the frame being stacked (Esc)",
    };
    let clicked = ui
        .add(button("Cancel").shortcut_text("Esc"))
        .on_hover_text(hint)
        .clicked();
    clicked || shortcut
}
