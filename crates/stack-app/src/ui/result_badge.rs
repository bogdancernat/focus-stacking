//! A check mark on a library thumbnail, for a stack that has a finished result.

use eframe::egui;
use egui::{Align2, FontId, Painter, Rect, Stroke, Vec2};
use egui_phosphor::regular as icons;

use crate::ui::fonts;
use crate::ui::theme;

/// Radius of the badge, in points: big enough to spot while scrolling, small enough
/// to leave most of a 48 × 36 thumbnail visible.
const RADIUS: f32 = 7.0;

/// Size of the check mark inside the badge, in points.
const GLYPH_SIZE: f32 = 10.0;

/// Width of the dark ring that sets the badge apart from a bright thumbnail, in points.
const RING_WIDTH: f32 = 1.5;

/// Gap between the badge and the thumbnail's edges, in points.
const INSET: f32 = 2.0;

/// Paints the badge in the bottom-right corner of `thumbnail`.
pub fn paint(painter: &Painter, thumbnail: Rect) {
    let center = thumbnail.right_bottom() - Vec2::splat(RADIUS + INSET);
    let palette = theme::palette(painter.ctx());
    let ring = Stroke::new(RING_WIDTH, palette.canvas);
    painter.circle(center, RADIUS, palette.accent, ring);
    let font = FontId::new(GLYPH_SIZE, fonts::icons());
    painter.text(
        center,
        Align2::CENTER_CENTER,
        icons::CHECK_FAT,
        font,
        palette.text_on_accent,
    );
}
