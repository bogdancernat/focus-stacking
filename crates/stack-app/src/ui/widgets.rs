//! Small styled building blocks shared by the panels.
//!
//! Icons must go through [`icon`] or [`icon_and_text`]: they need the icon
//! font family, which plain text never falls back to.

use eframe::egui;
use egui::text::LayoutJob;
use egui::{
    Align, Button, Color32, FontFamily, FontId, IntoAtoms, Label, Layout, Popup, RichText,
    TextFormat, Vec2, WidgetText,
};
use egui_phosphor::regular as icons;

use crate::ui::fonts;
use crate::ui::segmented;
use crate::ui::theme;

/// Space between an icon and the text after it, in points.
const ICON_GAP: f32 = 6.0;

/// Height of a line with a label and its value: a little taller than the text, so
/// a list of them breathes.
const VALUE_ROW_HEIGHT: f32 = 20.0;

/// A Phosphor icon, such as `egui_phosphor::regular::FOLDER_OPEN`.
///
/// Pair it with text in a button as `Button::new((icon(...), "Label"))`.
pub fn icon(glyph: &str) -> RichText {
    RichText::new(glyph)
        .family(fonts::icons())
        .size(theme::ICON_SIZE)
}

/// An icon followed by text, as one label in one color.
pub fn icon_and_text(glyph: &str, text: &str, color: Color32) -> LayoutJob {
    icon_and_text_sized(glyph, text, color, theme::BODY_SIZE)
}

/// An icon followed by text `text_size` points tall, as one label in one color. The
/// icon keeps to the text's scale.
pub fn icon_and_text_sized(glyph: &str, text: &str, color: Color32, text_size: f32) -> LayoutJob {
    let icon_size = theme::ICON_SIZE * text_size / theme::BODY_SIZE;
    let mut job = LayoutJob::default();
    append(&mut job, glyph, icon_font(icon_size), color, 0.0);
    append(&mut job, text, text_font(text_size), color, ICON_GAP);
    job
}

/// What a [`trash_menu_button`] for one library entry says.
pub const MOVE_TO_TRASH: &str = "Move to Trash…";

/// The entry of a context menu that moves files to the Trash, reading `label`, in red since it removes files.
/// Closes the menu when clicked. Returns whether it was clicked.
pub fn trash_menu_button(ui: &mut egui::Ui, label: &str) -> bool {
    let error = theme::palette(ui.ctx()).error;
    let label = icon_and_text(icons::TRASH, label, error);
    let clicked = ui.button(label).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// A dimmed label on the left with its value on the right, on a line of fixed height.
/// A value too long for the line is cut short, with the full text on hover.
pub fn labeled_value(ui: &mut egui::Ui, label: &str, value: impl Into<WidgetText>) {
    labeled_row(ui, label, |ui| {
        ui.add(Label::new(value).truncate());
    });
}

/// A dimmed label on the left, and what `add_value` adds laid out right to left from
/// the line's right end, on a line of fixed height. Returns what `add_value` returns.
pub fn labeled_row<R>(
    ui: &mut egui::Ui,
    label: &str,
    add_value: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let size = Vec2::new(ui.available_width(), VALUE_ROW_HEIGHT);
    let text_weak = theme::palette(ui.ctx()).text_weak;
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.label(RichText::new(label).color(text_weak));
        ui.with_layout(Layout::right_to_left(Align::Center), add_value)
            .inner
    })
    .inner
}

/// The one prominent action of a panel: full width, filled with the accent color.
pub fn primary_button(ui: &egui::Ui, glyph: &str, text: &str) -> Button<'static> {
    let palette = theme::palette(ui.ctx());
    let glyph = icon(glyph).color(palette.text_on_accent);
    let label = RichText::new(text)
        .family(fonts::semibold())
        .color(palette.text_on_accent);
    let size = Vec2::new(ui.available_width(), theme::PRIMARY_BUTTON_HEIGHT);
    Button::new((glyph, label))
        .fill(palette.accent)
        .corner_radius(theme::ROW_CORNER_RADIUS)
        .min_size(size)
}

/// Shows `add_contents` as `response`'s right-click menu, in the app's menu style.
pub fn context_menu(response: &egui::Response, add_contents: impl FnOnce(&mut egui::Ui)) {
    Popup::context_menu(response)
        .style(theme::menu_style)
        .show(add_contents);
}

/// A toolbar button: its frame shows only under the pointer, and it is as tall as the
/// toolbar's view switch.
pub fn toolbar_button<'a>(contents: impl IntoAtoms<'a>) -> Button<'a> {
    Button::new(contents)
        .frame_when_inactive(false)
        .corner_radius(theme::ROW_CORNER_RADIUS)
        .min_size(Vec2::new(0.0, segmented::HEIGHT))
}

/// Whether a toolbar button that stays on is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToggleState {
    On,
    Off,
}

/// A [`toolbar_button`] that stays lit while it is on: a wash of the accent under dark
/// or light text as the theme has it, as in the segmented controls.
pub fn toggle_button(
    ui: &egui::Ui,
    glyph: &str,
    label: Option<&str>,
    state: ToggleState,
) -> Button<'static> {
    let palette = theme::palette(ui.ctx());
    // egui's own selected look is made for a solid accent, which it leaves out here.
    let color = match state {
        ToggleState::On => palette.text_strong,
        ToggleState::Off => palette.text,
    };
    let glyph = icon(glyph).color(color);
    let button = match label {
        Some(label) => toolbar_button((glyph, RichText::new(label).color(color))),
        None => toolbar_button(glyph),
    };
    match state {
        ToggleState::On => button
            .selected(true)
            .frame_when_inactive(true)
            .fill(palette.selection_fill),
        ToggleState::Off => button.selected(false),
    }
}

/// A large faint icon over a title and a hint, for panels with nothing to show.
///
/// Built as one multi-line label so it can be centered in the available space.
pub fn empty_state(ui: &mut egui::Ui, glyph: &str, title: &str, hint: &str) {
    let icon = icon_font(theme::EMPTY_STATE_ICON_SIZE);
    let body = text_font(theme::BODY_SIZE);
    let small = text_font(theme::SMALL_SIZE);
    let title = format!("\n{title}\n");

    let palette = theme::palette(ui.ctx());
    let mut job = LayoutJob::default();
    append(&mut job, glyph, icon, palette.text_faint, 0.0);
    append(&mut job, &title, body, palette.text, 0.0);
    append(&mut job, hint, small, palette.text_weak, 0.0);

    ui.centered_and_justified(|ui| ui.label(job));
}

fn icon_font(size: f32) -> FontId {
    FontId::new(size, fonts::icons())
}

fn text_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn append(job: &mut LayoutJob, text: &str, font_id: FontId, color: Color32, leading_space: f32) {
    let format = TextFormat {
        font_id,
        color,
        // Icons are taller than text; keep both centered on the same line.
        valign: Align::Center,
        ..Default::default()
    };
    job.append(text, leading_space, format);
}
