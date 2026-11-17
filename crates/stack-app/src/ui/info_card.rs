//! A card at the top of a side panel: an accent icon beside a title over a subtitle,
//! such as the opened folder in the library, or the selection in the inspector.

use eframe::egui;
use egui::{Align2, FontId, Rect, Sense, Vec2};

use crate::ui::fonts;
use crate::ui::theme;
use crate::ui::two_line_text::TwoLineText;

/// Height of a card: room for its two lines.
const HEIGHT: f32 = 48.0;
/// Space between the card's edge and its contents.
const PADDING: f32 = 10.0;
/// Size of the card's icon: a little bigger than the icons in text, since it stands
/// beside two lines.
const ICON_SIZE: f32 = 22.0;
/// Space between the card's icon and its text.
const ICON_GAP: f32 = 10.0;

/// Shows a card the full width of `ui` with `glyph`, a Phosphor icon, beside `text`.
/// Returns its response, for a tooltip.
pub fn show(ui: &mut egui::Ui, glyph: &str, text: &TwoLineText<'_>) -> egui::Response {
    let size = Vec2::new(ui.available_width(), HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let palette = theme::palette(ui.ctx());
    let painter = ui.painter();
    painter.rect_filled(rect, theme::ROW_CORNER_RADIUS, palette.card_fill);

    let inner = rect.shrink(PADDING);
    let icon_font = FontId::new(ICON_SIZE, fonts::icons());
    let icon = painter.layout_no_wrap(glyph.to_owned(), icon_font, palette.accent);
    let icon_rect = Align2::LEFT_CENTER.align_size_within_rect(icon.size(), inner);
    painter.galley(icon_rect.min, icon, palette.accent);

    let text_left = icon_rect.right() + ICON_GAP;
    let text_rect = Rect::from_x_y_ranges(text_left..=inner.right(), inner.y_range());
    let title_font = FontId::new(theme::BODY_SIZE, fonts::semibold());
    text.paint(ui, text_rect, title_font, palette.text_strong);
    response
}
