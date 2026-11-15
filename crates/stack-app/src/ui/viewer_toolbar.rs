//! The viewer's toolbar: zoom buttons and the Frame / Result / Depth view switch.
//!
//! Placeholder for now: the buttons are disabled until M5 adds zoom and view modes.

use eframe::egui;
use egui::Button;
use egui_phosphor::regular as icons;

use crate::ui::theme;
use crate::ui::widgets;

pub fn show(ui: &mut egui::Ui) {
    egui::Panel::top("viewer_toolbar")
        .frame(theme::bar_frame())
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_enabled_ui(false, |ui| {
                    zoom_buttons(ui);
                    ui.separator();
                    view_switch(ui);
                });
            });
        });
}

fn zoom_buttons(ui: &mut egui::Ui) {
    ui.add(Button::new((widgets::icon(icons::CORNERS_OUT), "Fit")));
    ui.add(Button::new("100%"));
}

fn view_switch(ui: &mut egui::Ui) {
    ui.add(Button::selectable(true, "Frame"));
    ui.add(Button::selectable(false, "Result"));
    ui.add(Button::selectable(false, "Depth"));
}
