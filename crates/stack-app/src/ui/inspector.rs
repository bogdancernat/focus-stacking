//! Right panel: stack settings, output settings and the Stack button.

use std::ops::RangeInclusive;

use eframe::egui;
use egui::{Align, Checkbox, Layout};
use stack_core::{Alignment, StackSettings};

use crate::ui::slider::Slider;
use crate::ui::stack_controls::{self, StackAction, StackButton};
use crate::ui::theme;
use crate::ui::widgets;

/// Blur of the sharpness map, in pixels (the Gaussian's sigma). 0 turns it off;
/// past 10, transitions between frames turn soft.
const BLUR_RANGE: RangeInclusive<f32> = 0.0..=10.0;

/// The blur slider snaps to steps this large, in pixels.
const BLUR_STEP: f32 = 0.5;

/// Shows the panel, editing `settings` in place, and returns what the user asked
/// for with the Stack button.
pub fn show(
    ui: &mut egui::Ui,
    settings: &mut StackSettings,
    button: &StackButton,
) -> Option<StackAction> {
    egui::Panel::right("inspector")
        .resizable(true)
        .default_size(theme::SIDE_PANEL_WIDTH)
        .size_range(theme::SIDE_PANEL_WIDTH_RANGE)
        .frame(theme::panel_frame())
        .show(ui, |ui| {
            ui.heading("Inspector");
            // The settings of a running stack are fixed.
            let editable = !matches!(button, StackButton::Running { .. });
            ui.add_enabled_ui(editable, |ui| stack_settings(ui, settings));
            output_settings(ui);

            ui.with_layout(Layout::bottom_up(Align::Center), |ui| {
                stack_controls::show(ui, button)
            })
            .inner
        })
        .inner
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
