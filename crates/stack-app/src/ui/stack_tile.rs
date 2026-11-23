//! One stack in the viewer's grid: a big thumbnail with its result badge, over its
//! title and frame count.

use eframe::egui;
use egui::{FontFamily, FontId, Rect, Sense, Spinner, Vec2};

use crate::tile_size::TileSize;
use crate::ui::library_row::{self, RowSelection};
use crate::ui::result_badge;
use crate::ui::stack_row::{self, StackActivity, StackRow};
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::ui::two_line_text::TwoLineText;

/// Room around the thumbnail and the text, inside the tile's highlight.
const PADDING: f32 = 6.0;

/// Height of the title and subtitle under the thumbnail.
const TEXT_HEIGHT: f32 = 36.0;

/// Size of the spinner over the stack being stacked.
const SPINNER_SIZE: f32 = 24.0;

/// The width of a tile whose thumbnail is `size`, in points.
pub fn width(size: TileSize) -> f32 {
    size.width() + 2.0 * PADDING
}

/// Shows `row`'s stack as a tile with a thumbnail of `size`, lit as `selection` says.
/// Hovering its badge says what it means. Returns the tile's response, for clicks and
/// its context menu.
pub fn show(
    ui: &mut egui::Ui,
    row: &StackRow<'_>,
    selection: RowSelection,
    size: TileSize,
) -> egui::Response {
    let thumbnail = size.thumbnail();
    let content = Vec2::new(thumbnail.x, thumbnail.y + TEXT_HEIGHT);
    let (rect, mut response) =
        ui.allocate_exact_size(content + Vec2::splat(2.0 * PADDING), Sense::CLICK);
    let palette = theme::palette(ui.ctx());
    let fill = library_row::highlight_fill(palette, selection, &response);
    ui.painter()
        .rect_filled(rect, theme::ROW_CORNER_RADIUS, fill);

    let inner = rect.shrink(PADDING);
    let slot = Rect::from_min_size(inner.min, thumbnail);
    thumbnail_view::paint(&ui.painter_at(slot), row.thumbnail, slot);
    if row.activity == StackActivity::Stacking {
        let spinner = Rect::from_center_size(slot.center(), Vec2::splat(SPINNER_SIZE));
        Spinner::new().color(palette.accent).paint_at(ui, spinner);
    }

    let subtitle = stack_row::subtitle(row);
    let text = TwoLineText {
        title: row.title,
        subtitle: &subtitle,
    };
    let text_rect = Rect::from_min_max(slot.left_bottom(), inner.max);
    let title_font = FontId::new(theme::BODY_SIZE, FontFamily::Proportional);
    let title_color = library_row::title_color(palette, selection);
    text.paint(ui, text_rect, title_font, title_color);

    if let Some(badge) = row.badge {
        let badge_rect = result_badge::paint(ui.painter(), slot, badge);
        if ui.rect_contains_pointer(badge_rect) {
            response = response.on_hover_text(badge.hint());
        }
    }
    response
}
