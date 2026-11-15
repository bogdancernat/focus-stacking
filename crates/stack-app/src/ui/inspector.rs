//! Right panel: stack settings, output settings and the Stack button.
//!
//! Placeholder for now: the controls are disabled until M5 wires them to
//! the stacking pipeline.

use eframe::egui;
use egui::{Align, Checkbox, Layout};
use egui_phosphor::regular as icons;

use crate::selection::Selection;
use crate::ui::slider::Slider;
use crate::ui::theme;
use crate::ui::widgets;

pub fn show(ui: &mut egui::Ui, selection: Option<Selection>) {
    egui::Panel::right("inspector")
        .resizable(true)
        .default_size(theme::SIDE_PANEL_WIDTH)
        .size_range(theme::SIDE_PANEL_WIDTH_RANGE)
        .frame(theme::panel_frame())
        .show(ui, |ui| {
            ui.heading("Inspector");
            stack_settings(ui);
            output_settings(ui);

            ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                stack_button(ui, selection);
            });
        });
}

fn stack_settings(ui: &mut egui::Ui) {
    widgets::section_heading(ui, "Stack");

    // Stand-in values until the settings exist (task 5.1).
    let mut align = true;
    let mut blur_radius = 3;
    ui.add_enabled_ui(false, |ui| {
        ui.add(Checkbox::new(&mut align, "Align frames"));
        labeled_value(ui, "Blur radius", &blur_radius.to_string());
        ui.add(Slider::new(&mut blur_radius, 1..=10));
    });
}

/// A label on the left with its current value on the right, above a slider.
fn labeled_value(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(value);
        });
    });
}

fn output_settings(ui: &mut egui::Ui) {
    widgets::section_heading(ui, "Output");
    ui.label("16-bit TIFF");
    ui.weak("sRGB, lossless compression");
}

fn stack_button(ui: &mut egui::Ui, selection: Option<Selection>) {
    let hint = match selection {
        Some(Selection::StackFrame { .. }) => "Stacking is not available yet",
        Some(Selection::Single(_)) => "Single images can be previewed, but not stacked",
        None => "Select a stack in the library first",
    };
    ui.add_enabled(false, widgets::primary_button(ui, icons::STACK, "Stack"))
        .on_disabled_hover_text(hint);
}
