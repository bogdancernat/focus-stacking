//! The bar under the viewer's toolbar while a result is retouched: the frame to copy
//! from, the brush, and Done.

use eframe::egui;
use egui::{Align, Key, KeyboardShortcut, Layout, Modifiers, RichText, Sense, UiBuilder, Vec2};
use egui_phosphor::regular as icons;

use crate::brush_settings::BrushSettings;
use crate::retouch_overlays::FocusHighlight;
use crate::retouch_view::{HistoryStep, RetouchView, StepState};
use crate::ui::brush_controls;
use crate::ui::glass::Glass;
use crate::ui::segmented;
use crate::ui::theme;
use crate::ui::widgets::{self, ToggleState};

/// Undoes a stroke.
pub const UNDO_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Z);

/// Redoes the stroke undone last.
pub const REDO_SHORTCUT: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Z);

/// Highlights where the source frame is in focus, or stops.
pub const HIGHLIGHT_KEY: Key = Key::A;

/// Narrowest bar that holds everything in one row, in points.
const SINGLE_ROW_WIDTH: f32 = 900.0;

/// Extra space before the row's first icon, so it clears the bar's rounded corner.
const LEFT_TEXT_PADDING: f32 = 6.0;

/// What the user asked for with the Retouch button or in the bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RetouchAction {
    /// Start retouching the shown result.
    Start,
    /// Stop retouching.
    Done,
    /// Undo or redo a stroke.
    Step(HistoryStep),
    /// Take back everything retouched, once the user confirms.
    Reset,
    /// Paint with the brush set like this.
    SetBrush(BrushSettings),
    /// Highlight where the source frame is in focus, or stop.
    Highlight(FocusHighlight),
}

/// Shows the bar for `retouch`. Returns what the user asked for in it.
pub fn show(
    ui: &mut egui::Ui,
    glass: &mut Glass,
    retouch: &RetouchView<'_>,
) -> Option<RetouchAction> {
    let panel = egui::Panel::top("retouch_bar");
    glass.panel(ui, panel, theme::TOOLBAR_MARGIN, |ui| {
        // The side panels can leave too little room for everything in one row.
        if ui.available_width() >= SINGLE_ROW_WIDTH {
            return row(ui, |ui| {
                source(ui, retouch);
                let highlight = highlight_button(ui, retouch.highlight);
                ui.separator();
                let brush = brush_controls::show(ui, retouch.settings);
                let ended = ending(ui, retouch);
                highlight.or(brush.map(RetouchAction::SetBrush)).or(ended)
            });
        }
        let ended = row(ui, |ui| {
            source(ui, retouch);
            let highlight = highlight_button(ui, retouch.highlight);
            let ended = ending(ui, retouch);
            highlight.or(ended)
        });
        let brush = row(ui, |ui| brush_controls::show(ui, retouch.settings));
        ended.or(brush.map(RetouchAction::SetBrush))
    })
}

/// Lays out `add_contents` left to right in a row as tall as the toolbar's, everything
/// centered on one line.
fn row<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let size = Vec2::new(ui.available_width(), segmented::HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let layout = Layout::left_to_right(Align::Center);
    let mut row = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
    row.add_space(LEFT_TEXT_PADDING);
    add_contents(&mut row)
}

/// Undo, Redo, Reset all and Done, at the row's right end.
fn ending(ui: &mut egui::Ui, retouch: &RetouchView<'_>) -> Option<RetouchAction> {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let accent = theme::palette(ui.ctx()).accent;
        let label = (
            widgets::icon(icons::CHECK).color(accent),
            RichText::new("Done").color(accent),
        );
        let done = ui
            .add(widgets::toolbar_button(label))
            .on_hover_text("Stop retouching (Esc)")
            .clicked();
        ui.separator();
        let reset = reset_button(ui, retouch.reset);
        let step = history_buttons(ui, retouch);
        if done {
            Some(RetouchAction::Done)
        } else if reset {
            Some(RetouchAction::Reset)
        } else {
            step.map(RetouchAction::Step)
        }
    })
    .inner
}

/// Which frame is copied from, and how to pick another.
fn source(ui: &mut egui::Ui, retouch: &RetouchView<'_>) {
    let palette = theme::palette(ui.ctx());
    let text = match retouch.source_number {
        Some(number) => format!("Frame {number}"),
        None => "Preparing…".to_owned(),
    };
    ui.label(widgets::icon_and_text(
        icons::FILM_STRIP,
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

/// The button that highlights where the source frame is in focus, lit meanwhile.
fn highlight_button(ui: &mut egui::Ui, highlight: FocusHighlight) -> Option<RetouchAction> {
    let state = match highlight {
        FocusHighlight::On => ToggleState::On,
        FocusHighlight::Off => ToggleState::Off,
    };
    let button = widgets::toggle_button(ui, icons::HIGHLIGHTER, Some("Focus areas"), state);
    let hint = format!(
        "Highlight where this frame is in focus ({})\n\n\
        Teal: the result already uses this frame.\n\
        Pale teal: this frame should be about as sharp.\n\
        Dark: painting from this frame would blur the result.",
        HIGHLIGHT_KEY.name()
    );
    let clicked = ui.add(button).on_hover_text(hint).clicked();
    clicked.then(|| RetouchAction::Highlight(highlight.toggled()))
}

/// The button that takes back everything retouched. Returns whether it was clicked.
fn reset_button(ui: &mut egui::Ui, state: StepState) -> bool {
    let label = (widgets::icon(icons::ARROW_COUNTER_CLOCKWISE), "Reset all");
    let button = widgets::toolbar_button(label);
    ui.add_enabled(state == StepState::Available, button)
        .on_hover_text("Remove all retouches from this result")
        .clicked()
}

/// Undo and Redo, laid out right to left. Returns the one clicked.
fn history_buttons(ui: &mut egui::Ui, retouch: &RetouchView<'_>) -> Option<HistoryStep> {
    let buttons = [
        (
            HistoryStep::Redo,
            retouch.redo,
            icons::ARROW_U_UP_RIGHT,
            "Redo the stroke undone last",
            REDO_SHORTCUT,
        ),
        (
            HistoryStep::Undo,
            retouch.undo,
            icons::ARROW_U_UP_LEFT,
            "Undo the last stroke",
            UNDO_SHORTCUT,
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
