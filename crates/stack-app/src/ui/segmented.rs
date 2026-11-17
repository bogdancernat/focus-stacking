//! A segmented control: mutually exclusive options side by side in one rounded track,
//! the chosen one lit with the accent, as the view switch and the smoothing setting use.

use eframe::egui;
use egui::{Align2, Color32, CornerRadius, FontFamily, FontId, Rect, Sense, Vec2};

use crate::ui::theme;

/// Height of the control.
pub const HEIGHT: f32 = 26.0;
/// Space between the track's edge and the segments.
const INSET: f32 = 2.0;
/// Space between the longest label and its segment's sides.
const LABEL_PADDING: f32 = 14.0;
/// Rounding of a segment, so it nests in the track's corners.
const SEGMENT_CORNER_RADIUS: CornerRadius = CornerRadius::same(4);

/// Whether a segment is chosen, can be chosen, or not now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentState {
    Chosen,
    Available,
    /// Can't be chosen now, for this reason, shown on hover.
    Unavailable(&'static str),
}

/// One option of a segmented control.
pub struct Segment<'a> {
    pub label: &'a str,
    /// What choosing it does, shown on hover.
    pub hint: &'a str,
    pub state: SegmentState,
}

/// The width the control needs: as many equal segments as there are, each fitting
/// the longest label.
pub fn fit_width(ui: &egui::Ui, segments: &[Segment<'_>]) -> f32 {
    let widest = segments
        .iter()
        .map(|segment| label_width(ui, segment.label))
        .fold(0.0, f32::max);
    let count = segments.len() as f32;
    count * (widest + 2.0 * LABEL_PADDING) + 2.0 * INSET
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
        SegmentState::Chosen | SegmentState::Unavailable(_) => Sense::hover(),
    };
    let response = ui.interact(rect, ui.scope_id().with(id_salt), sense);
    let palette = theme::palette(ui.ctx());
    let (fill, text) = match segment.state {
        SegmentState::Chosen => (palette.selection_fill, palette.text_strong),
        SegmentState::Available if response.hovered() => (palette.row_hover_fill, palette.text),
        SegmentState::Available => (Color32::TRANSPARENT, palette.text),
        SegmentState::Unavailable(_) => (Color32::TRANSPARENT, palette.text_faint),
    };
    let painter = ui.painter();
    painter.rect_filled(rect, SEGMENT_CORNER_RADIUS, fill);
    let font = FontId::new(theme::BODY_SIZE, FontFamily::Proportional);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        segment.label,
        font,
        text,
    );

    let hint = match segment.state {
        SegmentState::Unavailable(reason) => reason,
        SegmentState::Chosen | SegmentState::Available => segment.hint,
    };
    response.on_hover_text(hint).clicked()
}

fn label_width(ui: &egui::Ui, label: &str) -> f32 {
    let font = FontId::new(theme::BODY_SIZE, FontFamily::Proportional);
    let text = theme::palette(ui.ctx()).text;
    ui.painter()
        .layout_no_wrap(label.to_owned(), font, text)
        .size()
        .x
}
