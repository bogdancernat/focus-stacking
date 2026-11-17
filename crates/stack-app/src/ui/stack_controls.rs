//! The inspector's Stack / Cancel button, with stacking progress above it, pinned in
//! the inspector's footer.

use eframe::egui;
use egui::{Align, Button, Key, KeyboardShortcut, Label, Layout, Modifiers, RichText, Vec2};
use egui_phosphor::regular as icons;
use stack_core::Progress;

use crate::stack_queue::QueuePosition;
use crate::ui::progress_line;
use crate::ui::theme;
use crate::ui::widgets;

/// Starts stacking the selected stack.
const STACK_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter);

/// Stops the running stack.
const CANCEL_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Escape);

/// Height of the line saying what the running stack is doing.
const PROGRESS_TEXT_HEIGHT: f32 = 16.0;
/// Space between that line and the progress line under it.
const PROGRESS_GAP: f32 = 6.0;
/// Space between the progress line and the Cancel button.
const BUTTON_GAP: f32 = 12.0;

/// What the Stack button can do right now.
pub enum StackButton {
    /// Stacking cannot start, for this reason, shown as the button's tooltip.
    Unavailable(&'static str),
    /// The selected stack can be stacked.
    Ready,
    /// A stack is being stacked.
    Running {
        progress: Option<Progress>,
        /// Where the stack stands in its batch, when Stack All is running.
        queue: Option<QueuePosition>,
        /// The user asked to stop, and the job is finishing its current frame.
        cancelling: bool,
    },
}

/// What the user asked for, with the button or its shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackAction {
    Start,
    Cancel,
}

/// How tall the controls for `button` are, for the footer they are pinned in.
pub fn height(button: &StackButton) -> f32 {
    match button {
        StackButton::Running { .. } => {
            PROGRESS_TEXT_HEIGHT
                + PROGRESS_GAP
                + progress_line::LINE_HEIGHT
                + BUTTON_GAP
                + theme::PRIMARY_BUTTON_HEIGHT
        }
        StackButton::Unavailable(_) | StackButton::Ready => theme::PRIMARY_BUTTON_HEIGHT,
    }
}

/// Shows the controls, exactly [`height`] tall. Returns what the user asked for.
pub fn show(ui: &mut egui::Ui, button: &StackButton) -> Option<StackAction> {
    // The gaps are set here, so the height matches `height`.
    ui.spacing_mut().item_spacing.y = 0.0;
    match button {
        StackButton::Unavailable(reason) => {
            ui.add_enabled(false, stack_button(ui))
                .on_disabled_hover_text(*reason);
            None
        }
        StackButton::Ready => {
            let shortcut = ui.input_mut(|input| input.consume_shortcut(&STACK_SHORTCUT));
            let clicked = ui
                .add(stack_button(ui))
                .on_hover_text("Stack the selected stack")
                .clicked();
            (clicked || shortcut).then_some(StackAction::Start)
        }
        StackButton::Running {
            progress,
            queue,
            cancelling,
        } => {
            progress_text(ui, *progress, *queue);
            ui.add_space(PROGRESS_GAP);
            progress_line::show(ui, progress_line::fraction(*progress), ui.available_width());
            ui.add_space(BUTTON_GAP);
            cancel_button(ui, *cancelling, *queue)
        }
    }
}

/// The accent Stack button, with its shortcut.
fn stack_button(ui: &egui::Ui) -> Button<'static> {
    let shortcut = ui.ctx().format_shortcut(&STACK_SHORTCUT);
    // Dimmer than the label, as shortcuts are on other buttons.
    let dimmed = theme::palette(ui.ctx()).text_on_accent.gamma_multiply(0.7);
    let shortcut = RichText::new(shortcut).color(dimmed);
    widgets::primary_button(ui, icons::STACK, "Stack").shortcut_text(shortcut)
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

fn cancel_button(
    ui: &mut egui::Ui,
    cancelling: bool,
    queue: Option<QueuePosition>,
) -> Option<StackAction> {
    let size = Vec2::new(ui.available_width(), theme::PRIMARY_BUTTON_HEIGHT);
    let button = |label| {
        Button::new((widgets::icon(icons::X), label))
            .min_size(size)
            .corner_radius(theme::ROW_CORNER_RADIUS)
    };
    if cancelling {
        ui.add_enabled(false, button("Cancelling…"));
        return None;
    }
    let shortcut = ui.input_mut(|input| input.consume_shortcut(&CANCEL_SHORTCUT));
    let hint = match queue {
        Some(_) => {
            "Stop after the frame being stacked, and skip the stacks still waiting. \
            The TIFFs already saved stay. (Esc)"
        }
        None => "Stop after the frame being stacked (Esc)",
    };
    let clicked = ui
        .add(button("Cancel").shortcut_text("Esc"))
        .on_hover_text(hint)
        .clicked();
    (clicked || shortcut).then_some(StackAction::Cancel)
}
