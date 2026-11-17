//! Headings in the side panels: the panel's title, and the small uppercase titles of
//! its sections and groups, as in a Finder sidebar.

use eframe::egui;
use egui::text::LayoutJob;
use egui::{
    Align, Align2, CornerRadius, FontFamily, FontId, Layout, Link, Rect, RichText, Sense,
    TextFormat, UiBuilder, Vec2,
};

use crate::ui::fonts;
use crate::ui::theme;

/// Height of a panel's title row: room for a button beside the title, so both side
/// panels' titles sit on the same line.
const TITLE_ROW_HEIGHT: f32 = 28.0;
/// Space between a panel's title row and what follows it.
const TITLE_GAP: f32 = 10.0;
/// Extra space between letters of a heading, in points. Small uppercase text reads
/// better slightly spread out.
const LETTER_SPACING: f32 = 0.8;
/// Space above a heading, setting its section apart from the one before.
const GAP_ABOVE: f32 = 16.0;
/// Space between a heading and the first thing under it.
const GAP_BELOW: f32 = 5.0;
/// Height of a heading: room for its count pill.
const HEIGHT: f32 = 18.0;
/// Space between a group's count and the edge of its pill.
const COUNT_PILL_PADDING: Vec2 = Vec2::new(6.0, 1.0);
/// Space between a group's link and its count pill.
const LINK_GAP: f32 = 8.0;

/// A panel's title, with `add_buttons` laid out right to left at the row's right end.
/// Returns what `add_buttons` returns.
pub fn title_row<R>(
    ui: &mut egui::Ui,
    title: &str,
    add_buttons: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let size = Vec2::new(ui.available_width(), TITLE_ROW_HEIGHT);
    // A fixed height, so the title and any button centre on the same line.
    let row = ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.heading(title);
        ui.with_layout(Layout::right_to_left(Align::Center), add_buttons)
            .inner
    });
    ui.add_space(TITLE_GAP);
    row.inner
}

/// The title of a section of controls.
pub fn section(ui: &mut egui::Ui, text: &str) {
    heading_line(ui, text);
    ui.add_space(GAP_BELOW);
}

/// The title of a group of entries, with how many there are on the right.
pub fn group(ui: &mut egui::Ui, text: &str, count: usize) {
    let line = heading_line(ui, text);
    paint_count(ui, line, count);
    ui.add_space(GAP_BELOW);
}

/// The title of a group of entries, with how many there are on the right and a small
/// accent `link` before that count. Returns the link's response.
pub fn group_with_link(ui: &mut egui::Ui, text: &str, count: usize, link: &str) -> egui::Response {
    let line = heading_line(ui, text);
    let pill = paint_count(ui, line, count);
    let room = line.with_max_x(pill.left() - LINK_GAP);
    let layout = Layout::right_to_left(Align::Center);
    let mut row = ui.new_child(UiBuilder::new().max_rect(room).layout(layout));
    let accent = theme::palette(ui.ctx()).accent;
    let response = row.add(Link::new(RichText::new(link).small().color(accent)));
    ui.add_space(GAP_BELOW);
    response
}

/// Paints `count` in a pill at the right end of a heading's `line`. Returns the pill.
fn paint_count(ui: &egui::Ui, line: Rect, count: usize) -> Rect {
    let palette = theme::palette(ui.ctx());
    let painter = ui.painter();
    let font = FontId::new(theme::SMALL_SIZE, FontFamily::Proportional);
    let count = painter.layout_no_wrap(count.to_string(), font, palette.text_weak);
    let pill_size = count.size() + 2.0 * COUNT_PILL_PADDING;
    let pill = Align2::RIGHT_CENTER.align_size_within_rect(pill_size, line);
    painter.rect_filled(
        pill,
        CornerRadius::from(pill.height() / 2.0),
        palette.card_fill,
    );
    painter.galley(pill.min + COUNT_PILL_PADDING, count, palette.text_weak);
    pill
}

/// Allocates a heading's line, with the space above it, and paints `text` on it.
/// Returns the line.
fn heading_line(ui: &mut egui::Ui, text: &str) -> Rect {
    ui.add_space(GAP_ABOVE);
    let size = Vec2::new(ui.available_width(), HEIGHT);
    let (line, _) = ui.allocate_exact_size(size, Sense::hover());
    let text_weak = theme::palette(ui.ctx()).text_weak;
    let format = TextFormat {
        font_id: FontId::new(theme::SMALL_SIZE, fonts::bold()),
        color: text_weak,
        extra_letter_spacing: LETTER_SPACING,
        ..Default::default()
    };
    let painter = ui.painter();
    let title = painter.layout_job(LayoutJob::single_section(text.to_uppercase(), format));
    let position = Align2::LEFT_CENTER.align_size_within_rect(title.size(), line);
    painter.galley(position.min, title, text_weak);
    line
}
