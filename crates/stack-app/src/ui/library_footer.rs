//! The library's footer: the Stack All button, pinned under the list so it stays in
//! reach however far the list is scrolled.

use eframe::egui;
use egui::{Button, Key, KeyboardShortcut, Modifiers, Vec2};
use egui_phosphor::regular as icons;

use crate::ui::pinned_footer;
use crate::ui::theme;
use crate::ui::widgets;

/// <kbd>Cmd</kbd>+<kbd>Shift</kbd>+<kbd>Enter</kbd>: Stack with Shift, for many stacks.
/// The library reads it before the inspector reads <kbd>Cmd</kbd>+<kbd>Enter</kbd>,
/// which egui would also match while Shift is held.
pub const STACK_ALL_SHORTCUT: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Enter);

/// Height of the Stack All button: as tall as the inspector's Stack button, so the two
/// footers line up.
const BUTTON_HEIGHT: f32 = theme::PRIMARY_BUTTON_HEIGHT;

/// Which stacks the Stack All button stacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchScope {
    /// Every stack in the folder, this many.
    All(usize),
    /// The stacks selected in the library, this many, at least two.
    Selected(usize),
}

/// What the Stack All button can do right now.
pub enum BatchButton {
    /// Nothing can be stacked now, for this reason, shown as the button's tooltip.
    Unavailable(&'static str),
    /// These stacks can be stacked.
    Ready(BatchScope),
}

/// Pins the footer to the bottom of `ui`, so whatever `ui` shows next fills the space
/// above it. Returns whether the Stack All button was clicked.
pub fn show(ui: &mut egui::Ui, batch: &BatchButton) -> bool {
    pinned_footer::show(ui, "library_footer", BUTTON_HEIGHT, |ui| {
        stack_all_button(ui, batch)
    })
}

/// The Stack All button, named for the stacks it stacks. Returns whether it was clicked.
fn stack_all_button(ui: &mut egui::Ui, batch: &BatchButton) -> bool {
    let shortcut = ui.ctx().format_shortcut(&STACK_ALL_SHORTCUT);
    let size = Vec2::new(ui.available_width(), BUTTON_HEIGHT);
    let (label, hint) = match batch {
        BatchButton::Unavailable(reason) => ("Stack All".to_owned(), *reason),
        BatchButton::Ready(BatchScope::All(count)) => (
            format!("Stack All ({count})"),
            "Stack every stack and save each result as a TIFF. \
            Cmd-click or Shift-click stacks to stack only those.",
        ),
        BatchButton::Ready(BatchScope::Selected(count)) => (
            format!("Stack Selected ({count})"),
            "Stack the selected stacks and save each result as a TIFF.",
        ),
    };
    let button = Button::new((widgets::icon(icons::STACK_PLUS), label))
        .shortcut_text(shortcut)
        .min_size(size)
        .corner_radius(theme::ROW_CORNER_RADIUS);
    match batch {
        BatchButton::Unavailable(_) => {
            ui.add_enabled(false, button).on_disabled_hover_text(hint);
            false
        }
        BatchButton::Ready(_) => ui.add(button).on_hover_text(hint).clicked(),
    }
}
