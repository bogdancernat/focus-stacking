//! The bar under the viewer's toolbar while a result is retouched: the frame to copy
//! from, the brush, and Done.

use eframe::egui;
use egui::{Key, KeyboardShortcut, Modifiers, RichText, Slider};
use egui_phosphor::regular as icons;

use crate::brush_settings::{BrushSettings, BrushTool, RADIUS_RANGE};
use crate::retouch_view::{HistoryStep, RetouchView, StepState};
use crate::ui::glass::Glass;
use crate::ui::theme;
use crate::ui::widgets;

/// Undoes a stroke.
pub const UNDO_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);

/// Redoes the stroke undone last.
pub const REDO_SHORTCUT: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z);

/// Width of the size and softness sliders, in points.
const SLIDER_WIDTH: f32 = 72.0;

/// What the user asked for with the Retouch button or in the bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RetouchAction {
    /// Start retouching the shown result.
    Start,
    /// Stop retouching.
    Done,
    /// Undo or redo a stroke.
    Step(HistoryStep),
    /// Paint with the brush set like this.
    SetBrush(BrushSettings),
}

/// Shows the bar for `retouch`. Returns what the user asked for in it.
pub fn show(
    ui: &mut egui::Ui,
    glass: &mut Glass,
    retouch: &RetouchView<'_>,
) -> Option<RetouchAction> {
    let panel = egui::Panel::top("retouch_bar");
    glass.panel(ui, panel, theme::TOOLBAR_MARGIN, |ui| {
        // Wrapped, as the side panels can leave little room.
        ui.horizontal_wrapped(|ui| {
            source(ui, retouch);
            ui.separator();
            let brush = brush_controls(ui, retouch.settings);
            ui.separator();
            let step = history_buttons(ui, retouch);
            ui.separator();
            let done = ui
                .add(widgets::toolbar_button("Done"))
                .on_hover_text("Stop retouching (Esc)");
            if done.clicked() {
                Some(RetouchAction::Done)
            } else {
                step.map(RetouchAction::Step)
                    .or(brush.map(RetouchAction::SetBrush))
            }
        })
        .inner
    })
}

/// Which frame is copied from, and how to pick another.
fn source(ui: &mut egui::Ui, retouch: &RetouchView<'_>) {
    let palette = theme::palette(ui.ctx());
    let text = match retouch.source_number {
        Some(number) => format!("From frame {number}"),
        None => "Preparing…".to_owned(),
    };
    ui.label(widgets::icon_and_text(
        icons::STAMP,
        &text,
        palette.text_strong,
    ))
    .on_hover_text(
        "The frame painting copies from.\n\n\
        ← and → step to its neighbours, and clicking a frame in the filmstrip picks it.\n\
        Option-click the image to pick the frame that is sharpest there.\n\
        Hold S to see the frame in place of the result.",
    );
    if retouch.source.is_none() {
        ui.spinner();
    }
}

/// Undo and Redo. Returns the one clicked.
fn history_buttons(ui: &mut egui::Ui, retouch: &RetouchView<'_>) -> Option<HistoryStep> {
    let buttons = [
        (
            HistoryStep::Undo,
            retouch.undo,
            icons::ARROW_U_UP_LEFT,
            "Undo the last stroke",
            UNDO_SHORTCUT,
        ),
        (
            HistoryStep::Redo,
            retouch.redo,
            icons::ARROW_U_UP_RIGHT,
            "Redo the stroke undone last",
            REDO_SHORTCUT,
        ),
    ];
    let mut picked = None;
    for (step, state, glyph, hint, shortcut) in buttons {
        let button = widgets::toolbar_button(widgets::icon(glyph));
        let hint = format!("{hint} ({})", ui.ctx().format_shortcut(&shortcut));
        let response = ui
            .add_enabled(state == StepState::Available, button)
            .on_hover_text(hint);
        if response.clicked() {
            picked = Some(step);
        }
    }
    picked
}

/// The brush's tool, size and softness. Returns the settings once the user changes them.
fn brush_controls(ui: &mut egui::Ui, settings: BrushSettings) -> Option<BrushSettings> {
    let mut picked = settings;
    let tools = [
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
            "Bring the stacked result back (E)",
        ),
    ];
    for (tool, glyph, label, hint) in tools {
        let button =
            widgets::toolbar_button((widgets::icon(glyph), label)).selected(settings.tool == tool);
        if ui.add(button).on_hover_text(hint).clicked() {
            picked.tool = tool;
        }
    }
    ui.spacing_mut().slider_width = SLIDER_WIDTH;
    let small = |text| RichText::new(text).small();
    ui.label(small("Size"));
    let radius = Slider::new(&mut picked.brush.radius, RADIUS_RANGE)
        .logarithmic(true)
        .show_value(false);
    ui.add(radius).on_hover_text("Brush size ([ and ])");
    ui.label(small("Softness"));
    let softness = Slider::new(&mut picked.brush.softness, 0.0..=1.0).show_value(false);
    ui.add(softness)
        .on_hover_text("How far the brush's edge fades");
    (picked != settings).then_some(picked)
}
