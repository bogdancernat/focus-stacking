//! The library's Stacks heading, with a Select All link while not every stack is
//! selected.

use eframe::egui;
use egui::{Key, KeyboardShortcut, Modifiers};

use crate::selected_stacks::SelectedStacks;
use crate::ui::headings;
use crate::ui::library::LibraryAction;

/// <kbd>Cmd</kbd>+<kbd>A</kbd>: selects every stack, as the Stacks heading's link does.
pub const SELECT_ALL_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::A);

/// The Stacks heading, with a Select All link while some of the `count` stacks, at
/// least two, are not `selected`. Returns the link's action when clicked.
pub fn show(ui: &mut egui::Ui, count: usize, selected: &SelectedStacks) -> Option<LibraryAction> {
    if count < 2 || selected.len() == count {
        headings::group(ui, "Stacks", count);
        return None;
    }
    let shortcut = ui.ctx().format_shortcut(&SELECT_ALL_SHORTCUT);
    let hint = format!("Select every stack, to stack or export them together ({shortcut})");
    headings::group_with_link(ui, "Stacks", count, "Select All")
        .on_hover_text(hint)
        .clicked()
        .then_some(LibraryAction::SelectAllStacks)
}
