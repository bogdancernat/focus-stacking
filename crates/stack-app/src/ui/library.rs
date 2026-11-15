//! Left panel: the opened folder's stacks, single images and unreadable files.
//!
//! Placeholder for now: folder opening and the stack list come in M1.

use eframe::egui;
use egui::{Button, Vec2};
use egui_phosphor::regular as icons;

use crate::ui::theme;
use crate::ui::widgets;

pub fn show(ui: &mut egui::Ui) {
    egui::Panel::left("library")
        .resizable(true)
        .default_size(theme::SIDE_PANEL_WIDTH)
        .size_range(theme::SIDE_PANEL_WIDTH_RANGE)
        .frame(theme::panel_frame())
        .show(ui, |ui| {
            ui.heading("Library");
            ui.add_space(theme::SECTION_GAP);
            open_folder_button(ui);

            widgets::section_heading(ui, "Stacks");
            ui.weak("Open a folder to find its focus stacks.");

            widgets::section_heading(ui, "Single images");
            ui.weak("None");
        });
}

fn open_folder_button(ui: &mut egui::Ui) {
    let label = (widgets::icon(icons::FOLDER_OPEN), "Open Folder…");
    let size = Vec2::new(ui.available_width(), 0.0);
    ui.add_enabled(false, Button::new(label).min_size(size))
        .on_disabled_hover_text("Not available yet");
}
