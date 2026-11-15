//! Small styled building blocks shared by the panels.
//!
//! Icons must go through [`icon`] or [`icon_and_text`]: they need the icon
//! font family, which plain text never falls back to.

use eframe::egui;
use egui::text::LayoutJob;
use egui::{
    Align, Align2, Button, Color32, FontFamily, FontId, Layout, RichText, Sense, TextFormat, Vec2,
    WidgetText,
};

use crate::ui::fonts;
use crate::ui::theme;

/// Extra space between letters of a section heading, in points.
/// Small uppercase text reads better slightly spread out.
const SECTION_LETTER_SPACING: f32 = 0.8;

/// Space between an icon and the text after it, in points.
const ICON_GAP: f32 = 6.0;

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
    let mut job = LayoutJob::default();
    append(&mut job, glyph, icon_font(theme::ICON_SIZE), color, 0.0);
    append(&mut job, text, text_font(theme::BODY_SIZE), color, ICON_GAP);
    job
}

/// A bold uppercase title on a band that spans the panel edge to edge.
/// Starts a group of controls.
pub fn section_heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(theme::SECTION_GAP);
    let size = Vec2::new(ui.available_width(), theme::SECTION_BAND_HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());

    // The panel's padding is outside our rect; grow into it to reach the edges.
    let padding = f32::from(theme::PANEL_PADDING);
    let band = rect.expand2(Vec2::new(padding, 0.0));
    ui.painter().rect_filled(band, 0.0, theme::SECTION_BAND);

    let format = TextFormat {
        font_id: FontId::new(theme::SMALL_SIZE, fonts::bold()),
        color: theme::TEXT,
        extra_letter_spacing: SECTION_LETTER_SPACING,
        ..Default::default()
    };
    let job = LayoutJob::single_section(text.to_uppercase(), format);
    let galley = ui.painter().layout_job(job);
    let position = Align2::LEFT_CENTER
        .align_size_within_rect(galley.size(), rect)
        .min;
    ui.painter().galley(position, galley, theme::TEXT);

    ui.add_space(theme::SECTION_GAP_BELOW);
}

/// A label on the left with its value on the right, on one line.
pub fn labeled_value(ui: &mut egui::Ui, label: &str, value: impl Into<WidgetText>) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(value);
        });
    });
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
