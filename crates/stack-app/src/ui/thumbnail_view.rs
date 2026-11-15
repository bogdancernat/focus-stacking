//! Draws a thumbnail fitted into a fixed-size slot, with a placeholder while it loads.

use eframe::egui;
use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Vec2};
use egui_phosphor::regular as icons;

use crate::thumbnails::Thumbnail;
use crate::ui::fonts;
use crate::ui::theme;

/// Texture coordinates that cover the whole texture.
const FULL_TEXTURE: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

/// Allocates a `size` slot and draws `thumbnail` inside it, keeping its aspect ratio.
pub fn show(ui: &mut egui::Ui, thumbnail: Option<&Thumbnail>, size: Vec2) -> egui::Response {
    let (slot, response) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(slot);
    painter.rect_filled(slot, theme::THUMBNAIL_CORNER_RADIUS, theme::CANVAS);

    match thumbnail {
        Some(Thumbnail::Ready(texture)) => {
            let image_rect = fit_within(texture.size_vec2(), slot);
            painter.image(texture.id(), image_rect, FULL_TEXTURE, Color32::WHITE);
        }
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
    response
}

/// The largest rectangle with the aspect ratio of `image_size`, centered in `slot`.
fn fit_within(image_size: Vec2, slot: Rect) -> Rect {
    let scale = (slot.width() / image_size.x).min(slot.height() / image_size.y);
    Rect::from_center_size(slot.center(), image_size * scale)
}
