//! A mark on a library thumbnail for a stack that has a result: whether the result is
//! out of date, exported, or only in the app's cache.

use eframe::egui;
use egui::{Align2, FontId, Painter, Pos2, Rect, Stroke, Vec2};
use egui_phosphor::regular as icons;

use crate::ui::fonts;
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

/// Size of the refresh icon on an out-of-date badge, in points: it fills the badge
/// inside its ring.
const REFRESH_SIZE: f32 = 11.0;

/// Width of the ring that sets the badge apart from a bright thumbnail, in points.
const RING_WIDTH: f32 = 1.5;

/// Gap between the badge and the thumbnail's edges, in points.
const INSET: f32 = 2.0;

/// What a stack's result badge says, from the most pressing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultBadge {
    /// The settings or the included frames changed since stacking: a refresh icon.
    OutOfDate,
    /// Exported, and the file holds this result: a filled check.
    Exported,
    /// Only in the app's cache: a hollow check.
    Cached,
}

impl ResultBadge {
    /// What the badge means, shown on hover.
    pub fn hint(self) -> &'static str {
        match self {
            Self::OutOfDate => {
                "Out of date: the settings or the frames changed since it was stacked. \
                Restack it to match."
            }
            Self::Exported => "Stacked and exported. The TIFF holds this result.",
            Self::Cached => {
                "Stacked. Only in the app's cache, which drops the oldest results when \
                full. Export to keep it."
            }
        }
    }
}

/// Paints `badge` in the bottom-right corner of `thumbnail`. Returns where it went.
pub fn paint(painter: &Painter, thumbnail: Rect, badge: ResultBadge) -> Rect {
    let center = thumbnail.right_bottom() - Vec2::splat(RADIUS + INSET);
    let palette = theme::palette(painter.ctx());
    let dark_ring = Stroke::new(RING_WIDTH, palette.canvas);
    match badge {
        ResultBadge::OutOfDate => {
            painter.circle(center, RADIUS, palette.warning, dark_ring);
            let font = FontId::new(REFRESH_SIZE, fonts::icons());
            let glyph = icons::ARROWS_CLOCKWISE;
            painter.text(center, Align2::CENTER_CENTER, glyph, font, palette.canvas);
        }
        ResultBadge::Exported => {
            painter.circle(center, RADIUS, palette.accent, dark_ring);
            paint_check(painter, center, palette.text_on_accent);
        }
        ResultBadge::Cached => {
            let accent_ring = Stroke::new(RING_WIDTH, palette.accent);
            painter.circle(center, RADIUS, palette.canvas, accent_ring);
            paint_check(painter, center, palette.accent);
        }
    }
    Rect::from_center_size(center, Vec2::splat(2.0 * RADIUS))
}

fn paint_check(painter: &Painter, center: Pos2, color: egui::Color32) {
    let check = CHECK_POINTS.map(|offset| center + offset).to_vec();
    painter.line(check, Stroke::new(CHECK_WIDTH, color));
}
