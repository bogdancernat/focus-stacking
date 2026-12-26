//! A segmented control: mutually exclusive options side by side in one rounded track,
//! the chosen one lit with the accent, as the smoothing setting uses.

use eframe::egui;
use egui::{Align2, Color32, CornerRadius, FontFamily, FontId, Rect, Sense, Vec2};

use crate::ui::theme;
use crate::ui::widgets;

/// Height of the control.
pub const HEIGHT: f32 = 26.0;
/// Space between the track's edge and the segments.
const INSET: f32 = 2.0;
/// Rounding of a segment, so it nests in the track's corners.
const SEGMENT_CORNER_RADIUS: CornerRadius = CornerRadius::same(4);

/// Whether a segment is the chosen one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentState {
    Chosen,
    Available,
}

/// One option of a segmented control.
pub struct Segment<'a> {
    /// An icon before the label.
    pub glyph: Option<&'a str>,
    pub label: &'a str,
    /// What choosing it does, shown on hover.
    pub hint: &'a str,
    pub state: SegmentState,
}

/// Shows `segments` side by side, equally wide, filling `rect`. `id_salt` tells
/// controls apart. Returns the index of the segment the user chose, if any.
pub fn show_at(
    ui: &mut egui::Ui,
    rect: Rect,
    id_salt: &str,
    segments: &[Segment<'_>],
) -> Option<usize> {
    let card_fill = theme::palette(ui.ctx()).card_fill;
    ui.painter()
        .rect_filled(rect, theme::ROW_CORNER_RADIUS, card_fill);
    let inner = rect.shrink(INSET);
    let width = inner.width() / segments.len().max(1) as f32;
    let mut chosen = None;
    for (index, segment) in segments.iter().enumerate() {
        let min = inner.min + Vec2::new(width * index as f32, 0.0);
        let segment_rect = Rect::from_min_size(min, Vec2::new(width, inner.height()));
        if show_segment(ui, segment_rect, (id_salt, index), segment) {
            chosen = Some(index);
        }
    }
    chosen
}

/// Shows one segment in `rect`. Returns whether the user chose it.
fn show_segment(
    ui: &mut egui::Ui,
    rect: Rect,
    id_salt: (&str, usize),
    segment: &Segment<'_>,
) -> bool {
    let sense = match segment.state {
        SegmentState::Available => Sense::click(),
        SegmentState::Chosen => Sense::hover(),
    };
    let response = ui.interact(rect, ui.scope_id().with(id_salt), sense);
    let palette = theme::palette(ui.ctx());
    let (fill, text) = match segment.state {
        SegmentState::Chosen => (palette.selection_fill, palette.text_strong),
        SegmentState::Available if response.hovered() => (palette.row_hover_fill, palette.text),
        SegmentState::Available => (Color32::TRANSPARENT, palette.text),
    };
    let painter = ui.painter();
    painter.rect_filled(rect, SEGMENT_CORNER_RADIUS, fill);
    let galley = match segment.glyph {
        Some(glyph) => painter.layout_job(widgets::icon_and_text(glyph, segment.label, text)),
        None => {
            let font = FontId::new(theme::BODY_SIZE, FontFamily::Proportional);
            painter.layout_no_wrap(segment.label.to_owned(), font, text)
        }
    };
    let place = Align2::CENTER_CENTER.anchor_size(rect.center(), galley.size());
    painter.galley(place.min, galley, text);
    response.on_hover_text(segment.hint).clicked()
}
