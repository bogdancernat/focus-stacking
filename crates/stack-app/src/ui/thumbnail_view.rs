//! Draws a thumbnail fitted into a fixed-size slot, with a placeholder while it loads,
//! and the tag and outline thumbnails can carry.
//! Also draws any texture fitted into a rectangle, for the viewer.

use eframe::egui;
use egui::epaint::RectShape;
use egui::{
    Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, TextureHandle,
    Vec2,
};
use egui_phosphor::regular as icons;

use crate::thumbnails::Thumbnail;
use crate::ui::fonts;
use crate::ui::theme;

/// Texture coordinates that cover the whole texture.
const FULL_TEXTURE: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

/// Gap between a tag and the thumbnail's top-left corner, in points.
const TAG_INSET: f32 = 3.0;

/// Room around a tag's text, in points.
const TAG_PADDING: Vec2 = Vec2::new(4.0, 1.0);

/// Roundness of a tag, in points.
const TAG_CORNER_RADIUS: f32 = 2.0;

/// Opacity of the ring around selected thumbnails the viewer doesn't show: clearly
/// selected, yet fainter than the shown one's.
const SELECTED_RING_OPACITY: f32 = 0.5;

/// Draws `thumbnail` fitted into `slot`, on a canvas-colored background, with a
/// `painter` clipped to the slot.
pub fn paint(painter: &Painter, thumbnail: Option<&Thumbnail>, slot: Rect) {
    let palette = theme::palette(painter.ctx());
    painter.rect_filled(slot, theme::THUMBNAIL_CORNER_RADIUS, palette.canvas);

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
                palette.error,
            );
        }
        // The empty slot is placeholder enough; thumbnails take a fraction of a second.
        Some(Thumbnail::Loading) | None => {}
    }
}

/// Draws `texture` as large as fits in `slot`, centered and keeping its aspect ratio,
/// with rounded corners.
pub fn paint_fitted(painter: &Painter, texture: &TextureHandle, slot: Rect) {
    let image_rect = fit_within(texture.size_vec2(), slot);
    let shape = RectShape::filled(image_rect, theme::THUMBNAIL_CORNER_RADIUS, Color32::WHITE);
    painter.add(shape.with_texture(texture.id(), FULL_TEXTURE));
}

/// Draws a small dark tag reading `text` in `color` in the top-left corner of `image`.
pub fn paint_tag(painter: &Painter, image: Rect, text: &str, color: Color32) {
    let font = FontId::new(theme::SMALL_SIZE, FontFamily::Proportional);
    let galley = painter.layout_no_wrap(text.to_owned(), font, color);
    let tag = Rect::from_min_size(
        image.left_top() + Vec2::splat(TAG_INSET),
        galley.size() + TAG_PADDING * 2.0,
    );
    painter.rect_filled(tag, TAG_CORNER_RADIUS, theme::TAG_BACKGROUND);
    painter.galley(tag.min + TAG_PADDING, galley, color);
}

/// Rings the thumbnail in `image` in the accent color, as the one the viewer shows.
/// Takes [`theme::SELECTION_MARGIN`] around it.
pub fn outline(ui: &egui::Ui, image: Rect) {
    paint_ring(ui, image, theme::palette(ui.ctx()).accent);
}

/// Rings the thumbnail in `image` more faintly than [`outline`], as one selected along
/// with the one the viewer shows.
pub fn outline_selected(ui: &egui::Ui, image: Rect) {
    let accent = theme::palette(ui.ctx()).accent;
    paint_ring(ui, image, accent.gamma_multiply(SELECTED_RING_OPACITY));
}

fn paint_ring(ui: &egui::Ui, image: Rect, color: Color32) {
    let stroke = Stroke::new(theme::SELECTION_STROKE_WIDTH, color);
    let ring = image.expand(theme::SELECTION_MARGIN);
    let radius = theme::SELECTION_CORNER_RADIUS;
    ui.painter()
        .rect_stroke(ring, radius, stroke, StrokeKind::Inside);
}

/// The largest rectangle with the aspect ratio of `image_size`, centered in `slot`.
pub fn fit_within(image_size: Vec2, slot: Rect) -> Rect {
    let scale = (slot.width() / image_size.x).min(slot.height() / image_size.y);
    Rect::from_center_size(slot.center(), image_size * scale)
}
