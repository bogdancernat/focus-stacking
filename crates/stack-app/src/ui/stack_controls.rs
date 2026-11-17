//! The inspector's Stack / Cancel button, with stacking progress above it.

use eframe::egui;
use egui::{Button, Key, KeyboardShortcut, Modifiers, ProgressBar, Vec2};
use egui_phosphor::regular as icons;
use stack_core::Progress;

use crate::stack_queue::QueuePosition;
use crate::ui::theme;
use crate::ui::widgets;

/// Starts stacking the selected stack.
const STACK_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter);

/// Stops the running stack.
const CANCEL_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Escape);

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

/// Draws the button, then the progress above it: call in a bottom-up layout.
pub fn show(ui: &mut egui::Ui, button: &StackButton) -> Option<StackAction> {
    match button {
        StackButton::Unavailable(reason) => {
            ui.add_enabled(false, widgets::primary_button(ui, icons::STACK, "Stack"))
                .on_disabled_hover_text(*reason);
            None
        }
        StackButton::Ready => {
            let shortcut = ui.input_mut(|input| input.consume_shortcut(&STACK_SHORTCUT));
            let clicked = ui
                .add(widgets::primary_button(ui, icons::STACK, "Stack"))
                .on_hover_text("Stack the selected stack (Cmd+Enter)")
                .clicked();
            (clicked || shortcut).then_some(StackAction::Start)
        }
        StackButton::Running {
            progress,
            queue,
            cancelling,
        } => {
            let action = cancel_button(ui, *cancelling, *queue);
            ui.add_space(theme::SECTION_GAP_BELOW);
            progress_bar(ui, *progress, *queue);
            action
        }
    }
}

fn cancel_button(
    ui: &mut egui::Ui,
    cancelling: bool,
    queue: Option<QueuePosition>,
) -> Option<StackAction> {
    let size = Vec2::new(ui.available_width(), theme::PRIMARY_BUTTON_HEIGHT);
    if cancelling {
        let button = Button::new((widgets::icon(icons::X), "Cancelling…")).min_size(size);
        ui.add_enabled(false, button);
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
        .add(Button::new((widgets::icon(icons::X), "Cancel")).min_size(size))
        .on_hover_text(hint)
        .clicked();
    (clicked || shortcut).then_some(StackAction::Cancel)
}

/// A bar labelled with the stage and frame count, such as "Stacking 12/20", after
/// the place in the batch, if any, such as "Stack 3 of 7 · Stacking 12/20".
pub fn progress_bar(ui: &mut egui::Ui, progress: Option<Progress>, queue: Option<QueuePosition>) {
    let (fraction, stage) = match progress {
        Some(progress) => (progress.fraction(), progress.to_string()),
        None => (0.0, "Starting…".to_owned()),
    };
    let label = match queue {
        Some(queue) => format!("{queue} · {stage}"),
        None => stage,
    };
    ui.add(ProgressBar::new(fraction).text(label).fill(theme::ACCENT));
}
