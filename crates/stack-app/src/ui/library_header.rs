//! The top of the library: its title with an Open Folder button, and a card for the
//! opened folder.

use std::path::Path;

use eframe::egui;
use egui::{Button, Key, KeyboardShortcut, Modifiers};
use egui_phosphor::regular as icons;

use crate::display_text::{display_name, display_path};
use crate::ui::headings;
use crate::ui::info_card;
use crate::ui::theme;
use crate::ui::two_line_text::TwoLineText;
use crate::ui::widgets;

/// <kbd>Cmd</kbd>+<kbd>O</kbd>, as in `PLAN.md` §7.
pub const OPEN_FOLDER_SHORTCUT: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND, Key::O);

/// The panel's title, with an Open Folder button at its right end.
/// Returns whether the button was clicked.
pub fn title_row(ui: &mut egui::Ui) -> bool {
    let shortcut = ui.ctx().format_shortcut(&OPEN_FOLDER_SHORTCUT);
    headings::title_row(ui, "Library", |ui| {
        let button = Button::new(widgets::icon(icons::FOLDER_OPEN))
            .frame_when_inactive(false)
            .corner_radius(theme::ROW_CORNER_RADIUS);
        ui.add(button)
            .on_hover_text(format!("Open Folder… ({shortcut})"))
            .clicked()
    })
}

/// A card with the opened folder's name over where it is. Hovering it shows the full path.
pub fn folder_card(ui: &mut egui::Ui, folder: &Path) {
    let name = display_name(folder);
    let location = folder.parent().map(display_path).unwrap_or_default();
    let text = TwoLineText {
        title: &name,
        subtitle: &location,
    };
    info_card::show(ui, icons::FOLDER, &text).on_hover_text(folder.display().to_string());
}
