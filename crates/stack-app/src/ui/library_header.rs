//! The top of the library: its title with an Add Folder button.

use eframe::egui;
use egui::{Button, Key, KeyboardShortcut, Modifiers};
use egui_phosphor::regular as icons;

use crate::ui::headings;
use crate::ui::theme;
use crate::ui::widgets;

/// <kbd>Cmd</kbd>+<kbd>O</kbd>, as Open Folder in `PLAN.md` §7: adding a folder to the
/// library also shows it.
pub const ADD_FOLDER_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);

/// The panel's title, with an Add Folder button at its right end.
/// Returns whether the button was clicked.
pub fn title_row(ui: &mut egui::Ui) -> bool {
    let shortcut = ui.ctx().format_shortcut(&ADD_FOLDER_SHORTCUT);
    headings::title_row(ui, "Library", |ui| {
        let button = Button::new(widgets::icon(icons::FOLDER_PLUS))
            .frame_when_inactive(false)
            .corner_radius(theme::ROW_CORNER_RADIUS);
        ui.add(button)
            .on_hover_text(format!("Add Folder… ({shortcut})"))
            .clicked()
    })
}
