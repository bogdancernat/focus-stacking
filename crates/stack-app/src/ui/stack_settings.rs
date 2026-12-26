//! The inspector's Stack section: whether to align the frames, and how much pyramid
//! fusion smooths the finest detail.

use eframe::egui;
use egui::{RichText, Sense, Vec2};
use stack_core::{Alignment, Smoothing, StackSettings};

use crate::ui::headings;
use crate::ui::segmented::{self, Segment, SegmentState};
use crate::ui::theme;
use crate::ui::toggle::Toggle;

/// The smoothing levels the inspector offers, in order, each with its tooltip.
const SMOOTHING_LEVELS: [(Smoothing, &str); 3] = [
    (
        Smoothing::Low,
        "The crispest fine detail. Smooth areas keep about a single frame's noise.",
    ),
    (
        Smoothing::Medium,
        "Crisp edges, with noise averaged away where frames are alike. \
        Best for most stacks.",
    ),
    (
        Smoothing::High,
        "The smoothest backgrounds, for noisy high-ISO stacks. \
        The very finest detail may soften slightly.",
    ),
];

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
    smoothing_switch(ui, &mut settings.smoothing);
}

/// The name of a smoothing level, as the inspector and the result's details show it.
pub fn smoothing_label(smoothing: Smoothing) -> &'static str {
    match smoothing {
        Smoothing::Low => "Low",
        Smoothing::Medium => "Medium",
        Smoothing::High => "High",
    }
}

/// A label above a segmented control with one segment per smoothing level.
fn smoothing_switch(ui: &mut egui::Ui, smoothing: &mut Smoothing) {
    let text_weak = theme::palette(ui.ctx()).text_weak;
    ui.label(RichText::new("Smoothing").color(text_weak));
    let segments = SMOOTHING_LEVELS.map(|(level, hint)| Segment {
        glyph: None,
        label: smoothing_label(level),
        hint,
        state: if *smoothing == level {
            SegmentState::Chosen
        } else {
            SegmentState::Available
        },
    });
    let size = Vec2::new(ui.available_width(), segmented::HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if let Some(index) = segmented::show_at(ui, rect, "smoothing", &segments)
        && let Some((level, _)) = SMOOTHING_LEVELS.get(index)
    {
        *smoothing = *level;
    }
}
