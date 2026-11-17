//! A check mark on a library thumbnail, for a stack that has a finished result.

use eframe::egui;
use egui::{Painter, Rect, Stroke, Vec2};

use crate::ui::theme;

/// Radius of the badge, in points: big enough to spot while scrolling, small enough
/// to leave most of a 48 × 36 thumbnail visible.
const RADIUS: f32 = 7.0;

/// The check mark's short stroke start, corner and long stroke end, from the badge's
/// center, in points. Drawn as a path rather than an icon glyph, because the loaded
/// Phosphor font only has outlined icons and the mark should read as solid.
const CHECK_POINTS: [Vec2; 3] = [
    Vec2::new(-3.3, 0.2),
    Vec2::new(-1.0, 2.5),
    Vec2::new(3.4, -2.3),
];

/// Thickness of the check mark, in points: bold enough to read as filled at this size.
const CHECK_WIDTH: f32 = 2.0;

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
    let check = CHECK_POINTS.map(|offset| center + offset).to_vec();
    painter.line(check, Stroke::new(CHECK_WIDTH, palette.text_on_accent));
}
