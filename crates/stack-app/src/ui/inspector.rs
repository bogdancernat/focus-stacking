//! Right panel: stack settings, output settings and the Stack button.

use std::ops::RangeInclusive;

use eframe::egui;
use egui::{Align, Checkbox, Layout};
use egui_phosphor::regular as icons;
use stack_core::{Alignment, StackSettings};

use crate::selection::Selection;
use crate::ui::slider::Slider;
use crate::ui::theme;
use crate::ui::widgets;

/// Blur of the sharpness map, in pixels (the Gaussian's sigma). 0 turns it off;
/// past 10, transitions between frames turn soft.
const BLUR_RANGE: RangeInclusive<f32> = 0.0..=10.0;

/// The blur slider snaps to steps this large, in pixels.
const BLUR_STEP: f32 = 0.5;

/// Shows the panel, editing `settings` in place.
pub fn show(ui: &mut egui::Ui, selection: Option<Selection>, settings: &mut StackSettings) {
    egui::Panel::right("inspector")
        .resizable(true)
        .default_size(theme::SIDE_PANEL_WIDTH)
        .size_range(theme::SIDE_PANEL_WIDTH_RANGE)
        .frame(theme::panel_frame())
        .show(ui, |ui| {
            ui.heading("Inspector");
            stack_settings(ui, settings);
            output_settings(ui);

            ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                stack_button(ui, selection);
            });
        });
}

fn stack_settings(ui: &mut egui::Ui, settings: &mut StackSettings) {
    widgets::section_heading(ui, "Stack");

    let mut align = settings.alignment != Alignment::Off;
    let align_hint = "Corrects focus breathing and small camera movement. \
        The result is cropped to the area every frame covers.";
    if ui
        .add(Checkbox::new(&mut align, "Align frames"))
        .on_hover_text(align_hint)
        .changed()
    {
        settings.alignment = if align {
            Alignment::Similarity
        } else {
            Alignment::Off
        };
    }

    let blur = &mut settings.focus.blur_sigma;
    labeled_value(ui, "Blur", &format!("{blur:.1} px"));
    let blur_hint = "How far sharpness spreads to neighbouring pixels. \
        More gives smoother transitions between frames, less keeps finer detail.";
    if ui
        .add(Slider::new(blur, BLUR_RANGE))
        .on_hover_text(blur_hint)
        .changed()
    {
        *blur = (*blur / BLUR_STEP).round() * BLUR_STEP;
    }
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
