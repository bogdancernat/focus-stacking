//! The inspector's Stack section: whether to align the frames, how to blend them,
//! and the blur of the weighted average.

use std::ops::RangeInclusive;

use eframe::egui;
use egui::{RichText, Sense, Vec2};
use stack_core::{Alignment, BlendMethod, StackSettings};

use crate::ui::headings;
use crate::ui::segmented::{self, Segment, SegmentState};
use crate::ui::slider::Slider;
use crate::ui::theme;
use crate::ui::toggle::Toggle;
use crate::ui::widgets;

/// The blend methods the inspector offers: each one's label and tooltip.
const BLEND_METHODS: [(BlendMethod, &str, &str); 2] = [
    (
        BlendMethod::Pyramid,
        "Pyramid",
        "Keeps the sharpest detail at every scale: crisp edges without halos. \
        Best for most stacks.",
    ),
    (
        BlendMethod::WeightedAverage,
        "Weighted",
        "Averages the frames, weighted by sharpness: smoother and lower in noise, \
        but blurred frames show as a soft outline around in-focus edges.",
    ),
];

/// Blur of the sharpness map, in pixels (the Gaussian's sigma). 0 turns it off;
/// past 10, transitions between frames turn soft.
const BLUR_RANGE: RangeInclusive<f32> = 0.0..=10.0;

/// The blur slider snaps to steps this large, in pixels.
const BLUR_STEP: f32 = 0.5;

/// Space between the settings, so each reads as its own line.
const SETTING_GAP: f32 = 6.0;

/// Shows the section, editing `settings` in place.
pub fn show(ui: &mut egui::Ui, settings: &mut StackSettings) {
    headings::section(ui, "Stack");

    let mut align = settings.alignment != Alignment::Off;
    let align_hint = "Corrects focus breathing, tripod bumps and handheld movement. \
        The result is cropped to the area every frame covers.";
    if ui
        .add(Toggle::new(&mut align, "Align frames"))
        .on_hover_text(align_hint)
        .changed()
    {
        settings.alignment = if align {
            Alignment::Auto
        } else {
            Alignment::Off
        };
    }

    ui.add_space(SETTING_GAP);
    blend_method_switch(ui, &mut settings.blend);
    // Pyramid fusion picks detail per band, without the sharpness map the blur smooths.
    if settings.blend != BlendMethod::WeightedAverage {
        return;
    }
    ui.add_space(SETTING_GAP);
    let blur = &mut settings.focus.blur_sigma;
    widgets::labeled_value(ui, "Blur", format!("{blur:.1} px"));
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

/// A label above a segmented control with one segment per blend method.
fn blend_method_switch(ui: &mut egui::Ui, blend: &mut BlendMethod) {
    ui.label(RichText::new("Method").color(theme::TEXT_WEAK));
    let segments = BLEND_METHODS.map(|(method, label, hint)| Segment {
        label,
        hint,
        state: if *blend == method {
            SegmentState::Chosen
        } else {
            SegmentState::Available
        },
    });
    let size = Vec2::new(ui.available_width(), segmented::HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if let Some(index) = segmented::show_at(ui, rect, "blend_method", &segments)
        && let Some((method, _, _)) = BLEND_METHODS.get(index)
    {
        *blend = *method;
    }
}
