//! Draws a thumbnail fitted into a fixed-size slot, with a placeholder while it loads.
//! Also draws any texture fitted into a rectangle, for the viewer.

use eframe::egui;
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Sense, TextureHandle, Vec2};
use egui_phosphor::regular as icons;

use crate::thumbnails::Thumbnail;
use crate::ui::fonts;
use crate::ui::theme;

/// Texture coordinates that cover the whole texture.
const FULL_TEXTURE: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

/// Allocates a `size` slot that responds to `sense`, and draws `thumbnail` inside it.
pub fn show(
    ui: &mut egui::Ui,
    thumbnail: Option<&Thumbnail>,
    size: Vec2,
    sense: Sense,
) -> egui::Response {
    let (slot, response) = ui.allocate_exact_size(size, sense);
    paint(&ui.painter_at(slot), thumbnail, slot);
    response
}

/// Draws `thumbnail` fitted into `slot`, on a canvas-colored background, with a
/// `painter` clipped to the slot.
pub fn paint(painter: &Painter, thumbnail: Option<&Thumbnail>, slot: Rect) {
    painter.rect_filled(slot, theme::THUMBNAIL_CORNER_RADIUS, theme::CANVAS);

    match thumbnail {
        Some(Thumbnail::Ready(texture)) => paint_fitted(painter, texture, slot),
        Some(Thumbnail::Failed) => {
            let font = FontId::new(theme::ICON_SIZE, fonts::icons());
            let glyph = icons::WARNING_CIRCLE;
            painter.text(
                slot.center(),
                Align2::CENTER_CENTER,
                glyph,
                font,
                theme::ERROR,
            );
        }
        // The empty slot is placeholder enough; thumbnails take a fraction of a second.
        Some(Thumbnail::Loading) | None => {}
    }
}

/// Draws `texture` as large as fits in `slot`, centered and keeping its aspect ratio.
pub fn paint_fitted(painter: &Painter, texture: &TextureHandle, slot: Rect) {
    let image_rect = fit_within(texture.size_vec2(), slot);
    painter.image(texture.id(), image_rect, FULL_TEXTURE, Color32::WHITE);
}

/// The largest rectangle with the aspect ratio of `image_size`, centered in `slot`.
pub fn fit_within(image_size: Vec2, slot: Rect) -> Rect {
    let scale = (slot.width() / image_size.x).min(slot.height() / image_size.y);
    Rect::from_center_size(slot.center(), image_size * scale)
}
