//! The library's Stacks heading, with a Select All link while not every stack shown
//! is selected.

use eframe::egui;
use egui::{Key, KeyboardShortcut, Modifiers};

use crate::selected_entries::SelectedEntries;
use crate::ui::headings;
use crate::ui::library::LibraryAction;

/// <kbd>Cmd</kbd>+<kbd>A</kbd>: selects every stack shown, as the Stacks heading's link
/// does.
pub const SELECT_ALL_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::A);

/// The Stacks heading with their `count`, with a Select All link while some of the
/// `shown` stacks, at least two, are not `selected`. Returns the link's action when
/// clicked.
pub fn show(
    ui: &mut egui::Ui,
    count: usize,
    shown: &[usize],
    selected: &SelectedEntries,
) -> Option<LibraryAction> {
    let all_selected = shown.iter().all(|&stack| selected.contains(stack));
    if shown.len() < 2 || all_selected {
        headings::group(ui, "Stacks", count);
        return None;
    }
    let shortcut = ui.ctx().format_shortcut(&SELECT_ALL_SHORTCUT);
    let hint = format!("Select every stack shown, to stack or export them together ({shortcut})");
    headings::group_with_link(ui, "Stacks", count, "Select All")
        .on_hover_text(hint)
        .clicked()
        .then_some(LibraryAction::SelectAllStacks)
}
