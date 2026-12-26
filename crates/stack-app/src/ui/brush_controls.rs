//! The retouching brush's controls: paint or erase, its size and its softness.

use std::ops::RangeInclusive;

use eframe::egui;
use egui::{Sense, Slider, Vec2};
use egui_phosphor::regular as icons;

use crate::brush_settings::{BrushSettings, BrushTool, RADIUS_RANGE};
use crate::ui::segmented::{self, Segment, SegmentState};
use crate::ui::theme;
use crate::ui::widgets;

/// Width of the switch between painting and erasing, in points.
const TOOL_SWITCH_WIDTH: f32 = 164.0;

/// Width of the size and softness sliders, in points.
const SLIDER_WIDTH: f32 = 72.0;

/// The tools: icon, name, and what each does.
const TOOLS: [(BrushTool, &str, &str, &str); 2] = [
    (
        BrushTool::Paint,
        icons::PAINT_BRUSH,
        "Paint",
        "Copy from the frame (B). Hold Space and drag to move the image.",
    ),
    (
        BrushTool::Erase,
        icons::ERASER,
        "Erase",
        "Bring the stacked result back, where outlined (E)",
    ),
];

/// Shows the controls at `settings`, side by side. Returns the settings once the user
/// changes them.
pub fn show(ui: &mut egui::Ui, settings: BrushSettings) -> Option<BrushSettings> {
    let mut picked = settings;
    if let Some(tool) = tool_switch(ui, settings.tool) {
        picked.tool = tool;
    }
    let brush = &mut picked.brush;
    let size_hint = format!("Size: {:.0} px across ([ and ])", 2.0 * brush.radius);
    let radius = Slider::new(&mut brush.radius, RADIUS_RANGE).logarithmic(true);
    slider(ui, icons::CIRCLE, radius, &size_hint);
    const WHOLE: RangeInclusive<f32> = 0.0..=1.0;
    let softness_hint = format!("Softness: the outer {:.0} % fades", 100.0 * brush.softness);
    let softness = Slider::new(&mut brush.softness, WHOLE);
    slider(ui, icons::CIRCLE_DASHED, softness, &softness_hint);
    (picked != settings).then_some(picked)
}

/// Paint and Erase in one track, `tool` lit. Returns the one the user switched to.
fn tool_switch(ui: &mut egui::Ui, tool: BrushTool) -> Option<BrushTool> {
    let segments = TOOLS.map(|(segment, glyph, label, hint)| Segment {
        glyph: Some(glyph),
        label,
        hint,
        state: if segment == tool {
            SegmentState::Chosen
        } else {
            SegmentState::Available
        },
    });
    let size = Vec2::new(TOOL_SWITCH_WIDTH, segmented::HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let chosen = segmented::show_at(ui, rect, "brush tool", &segments)?;
    TOOLS.get(chosen).map(|&(tool, ..)| tool)
}

/// `slider` after its icon, both explained by `hint`.
fn slider(ui: &mut egui::Ui, glyph: &str, slider: Slider<'_>, hint: &str) {
    ui.spacing_mut().slider_width = SLIDER_WIDTH;
    let color = theme::palette(ui.ctx()).text_weak;
    ui.label(widgets::icon(glyph).color(color))
        .on_hover_text(hint);
    ui.add(slider.show_value(false)).on_hover_text(hint);
}
