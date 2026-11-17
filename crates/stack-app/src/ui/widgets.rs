//! Small styled building blocks shared by the panels.
//!
//! Icons must go through [`icon`] or [`icon_and_text`]: they need the icon
//! font family, which plain text never falls back to.

use eframe::egui;
use egui::text::LayoutJob;
use egui::{
    Align, Button, Color32, FontFamily, FontId, Label, Layout, RichText, Sense, Stroke, TextFormat,
    Vec2, WidgetText,
};
use egui_phosphor::regular as icons;

use crate::ui::fonts;
use crate::ui::theme;

/// Space between an icon and the text after it, in points.
const ICON_GAP: f32 = 6.0;

/// Height of a line with a label and its value: a little taller than the text, so
/// a list of them breathes.
const VALUE_ROW_HEIGHT: f32 = 20.0;

/// Height of the divider between groups of a bar's contents: shorter than the bar,
/// so it separates without boxing anything in.
const DIVIDER_HEIGHT: f32 = 14.0;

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

/// The "Move to Trash…" entry of a context menu, in red since it removes files.
/// Closes the menu when clicked. Returns whether it was clicked.
pub fn trash_menu_button(ui: &mut egui::Ui) -> bool {
    let label = icon_and_text(icons::TRASH, "Move to Trash…", theme::ERROR);
    let clicked = ui.button(label).clicked();
    if clicked {
        ui.close();
    }
    clicked
}

/// A dimmed label on the left with its value on the right, on a line of fixed height.
/// A value too long for the line is cut short, with the full text on hover.
pub fn labeled_value(ui: &mut egui::Ui, label: &str, value: impl Into<WidgetText>) {
    let size = Vec2::new(ui.available_width(), VALUE_ROW_HEIGHT);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.label(RichText::new(label).color(theme::TEXT_WEAK));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(Label::new(value).truncate());
        });
    });
}

/// A short upright line between groups of a bar's contents.
pub fn bar_divider(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, DIVIDER_HEIGHT), Sense::hover());
    let stroke = Stroke::new(1.0, theme::HAIRLINE);
    ui.painter().vline(rect.center().x, rect.y_range(), stroke);
}

/// The one prominent action of a panel: full width, filled with the accent color.
pub fn primary_button(ui: &egui::Ui, glyph: &str, text: &str) -> Button<'static> {
    let glyph = icon(glyph).color(theme::TEXT_ON_ACCENT);
    let label = RichText::new(text)
        .family(fonts::semibold())
        .color(theme::TEXT_ON_ACCENT);
    let size = Vec2::new(ui.available_width(), theme::PRIMARY_BUTTON_HEIGHT);
    Button::new((glyph, label))
        .fill(theme::ACCENT)
        .corner_radius(theme::ROW_CORNER_RADIUS)
        .min_size(size)
}

/// A large faint icon over a title and a hint, for panels with nothing to show.
///
/// Built as one multi-line label so it can be centered in the available space.
pub fn empty_state(ui: &mut egui::Ui, glyph: &str, title: &str, hint: &str) {
    let icon = icon_font(theme::EMPTY_STATE_ICON_SIZE);
    let body = text_font(theme::BODY_SIZE);
    let small = text_font(theme::SMALL_SIZE);
    let title = format!("\n{title}\n");

    let mut job = LayoutJob::default();
    append(&mut job, glyph, icon, theme::TEXT_FAINT, 0.0);
    append(&mut job, &title, body, theme::TEXT, 0.0);
    append(&mut job, hint, small, theme::TEXT_WEAK, 0.0);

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
