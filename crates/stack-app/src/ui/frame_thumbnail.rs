//! One frame in the filmstrip: its thumbnail, dimmed and crossed out when the frame
//! is left out of stacking.

use eframe::egui;
use egui::{Align2, FontId, Painter, Rect, Sense, Vec2};
use egui_phosphor::regular as icons;

use crate::excluded_frames::FrameUse;
use crate::thumbnails::Thumbnail;
use crate::ui::fonts;
use crate::ui::theme;
use crate::ui::thumbnail_view;

/// Allocates a clickable `size` slot and draws the frame's `thumbnail` in it, marked
/// when the frame is excluded.
pub fn show(
    ui: &mut egui::Ui,
    thumbnail: Option<&Thumbnail>,
    size: Vec2,
    frame_use: FrameUse,
) -> egui::Response {
    // Not focusable: a focused widget would also move egui's focus on ← / →.
    let response = thumbnail_view::show(ui, thumbnail, size, Sense::CLICK);
    if frame_use == FrameUse::Excluded {
        paint_excluded(ui.painter(), response.rect);
    }
    response
}

/// Dims the thumbnail in `slot` and crosses it out, so excluded frames stand out
/// while scrubbing through the stack.
fn paint_excluded(painter: &Painter, slot: Rect) {
    painter.rect_filled(slot, theme::THUMBNAIL_CORNER_RADIUS, theme::EXCLUDED_DIM);
    let font = FontId::new(theme::OVERLAY_ICON_SIZE, fonts::icons());
    painter.text(
        slot.center(),
        Align2::CENTER_CENTER,
        icons::PROHIBIT,
        font,
        theme::TEXT,
    );
}
