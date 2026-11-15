//! Bottom strip: thumbnails of the selected stack's frames, in shot order.
//!
//! Placeholder for now: thumbnails come in task 1.7.

use eframe::egui;
use egui_phosphor::regular as icons;

use crate::ui::theme;
use crate::ui::widgets;

pub fn show(ui: &mut egui::Ui) {
    egui::Panel::bottom("filmstrip")
        .exact_size(theme::FILMSTRIP_HEIGHT)
        .frame(theme::panel_frame())
        .show(ui, |ui| {
            ui.centered_and_justified(|ui| {
                ui.label(widgets::icon_and_text(
                    icons::FILM_STRIP,
                    "Select a stack to see its frames here",
                    theme::TEXT_WEAK,
                ));
            });
        });
}
