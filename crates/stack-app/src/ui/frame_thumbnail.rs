//! One frame in the filmstrip: its thumbnail, dimmed and crossed out when the frame
//! is left out of stacking, over a bar showing how much it added to the result.

use eframe::egui;
use egui::{Align2, FontFamily, FontId, Painter, Pos2, Rect, Sense, Vec2};
use egui_phosphor::regular as icons;
use stack_core::Frame;

use crate::display_text::display_name;
use crate::excluded_frames::FrameUse;
use crate::frame_contributions::Contribution;
use crate::thumbnails::Thumbnail;
use crate::ui::fonts;
use crate::ui::theme;
use crate::ui::thumbnail_view;

/// Label of the tag on a frame that added next to nothing to the result.
const UNUSED_TAG: &str = "Unused";

/// Gap between the tag and the thumbnail's top-left corner, in points.
const TAG_INSET: f32 = 3.0;

/// Room around the tag's text, in points.
const TAG_PADDING: Vec2 = Vec2::new(4.0, 1.0);

/// Roundness of the tag and the bar, in points.
const CORNER_RADIUS: f32 = 2.0;

/// What a filmstrip thumbnail marks on its frame.
pub struct FrameMarks {
    pub frame_use: FrameUse,
    /// How much the frame added to the stack's result, if the stack has one and the
    /// frame was stacked.
    pub contribution: Option<Contribution>,
    /// The largest share of any frame, which fills a whole bar.
    pub max_share: f32,
}

/// Height of the thumbnail in a slot `slot_height` points high, above its bar.
pub fn thumbnail_height(slot_height: f32) -> f32 {
    slot_height - theme::CONTRIBUTION_BAR_HEIGHT - theme::CONTRIBUTION_BAR_GAP
}

/// The part of `slot` the thumbnail takes, above its bar.
pub fn image_rect(slot: Rect) -> Rect {
    let mut image = slot;
    image.set_height(thumbnail_height(slot.height()));
    image
}

/// Allocates a clickable `size` slot and draws the frame's `thumbnail` in it, with
/// its `marks`.
pub fn show(
    ui: &mut egui::Ui,
    thumbnail: Option<&Thumbnail>,
    size: Vec2,
    marks: &FrameMarks,
) -> egui::Response {
    // Not focusable: a focused widget would also move egui's focus on ← / →.
    let (slot, response) = ui.allocate_exact_size(size, Sense::CLICK);
    let image = image_rect(slot);
    let painter = ui.painter_at(slot);
    thumbnail_view::paint(&painter.with_clip_rect(image), thumbnail, image);
    if marks.frame_use == FrameUse::Excluded {
        paint_excluded(&painter, image);
    }
    if let Some(contribution) = marks.contribution {
        paint_bar(&painter, bar_rect(slot), contribution, marks.max_share);
        if let Contribution::Unused(_) = contribution {
            paint_unused_tag(&painter, image);
        }
    }
    response
}

/// The frame's number and file, whether it is excluded, and how much it added.
pub fn hint(index: usize, frame: &Frame, marks: &FrameMarks) -> String {
    let mut hint = format!("Frame {} · {}", index + 1, display_name(&frame.path));
    if marks.frame_use == FrameUse::Excluded {
        hint.push_str("\nExcluded from the stack");
    }
    match marks.contribution {
        Some(Contribution::Used(share)) => {
            hint.push_str(&format!(
                "\nSharpest in {:.1} % of the result",
                share * 100.0
            ));
        }
        Some(Contribution::Unused(share)) => {
            hint.push_str(&format!(
                "\nUnused: sharpest in only {:.1} % of the result",
                share * 100.0
            ));
        }
        None => {}
    }
    hint
}

/// Dims the thumbnail in `image` and crosses it out, so excluded frames stand out
/// while scrubbing through the stack.
fn paint_excluded(painter: &Painter, image: Rect) {
    painter.rect_filled(image, theme::THUMBNAIL_CORNER_RADIUS, theme::EXCLUDED_DIM);
    let font = FontId::new(theme::OVERLAY_ICON_SIZE, fonts::icons());
    painter.text(
        image.center(),
        Align2::CENTER_CENTER,
        icons::PROHIBIT,
        font,
        theme::palette(painter.ctx()).text,
    );
}

fn bar_rect(slot: Rect) -> Rect {
    let top = slot.bottom() - theme::CONTRIBUTION_BAR_HEIGHT;
    Rect::from_min_max(Pos2::new(slot.left(), top), slot.right_bottom())
}

/// A bar filled in proportion to the frame's share, relative to the largest share,
/// so the frames that matter most fill it.
fn paint_bar(painter: &Painter, bar: Rect, contribution: Contribution, max_share: f32) {
    let palette = theme::palette(painter.ctx());
    painter.rect_filled(bar, CORNER_RADIUS, palette.bar_track);
    let (share, color) = match contribution {
        Contribution::Used(share) => (share, palette.accent),
        Contribution::Unused(share) => (share, palette.warning),
    };
    let fraction = if max_share > 0.0 {
        (share / max_share).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut filled = bar;
    filled.set_width(bar.width() * fraction);
    painter.rect_filled(filled, CORNER_RADIUS, color);
}

fn paint_unused_tag(painter: &Painter, image: Rect) {
    let font = FontId::new(theme::SMALL_SIZE, FontFamily::Proportional);
    let warning = theme::palette(painter.ctx()).warning;
    let galley = painter.layout_no_wrap(UNUSED_TAG.to_owned(), font, warning);
    let tag = Rect::from_min_size(
        image.left_top() + Vec2::splat(TAG_INSET),
        galley.size() + TAG_PADDING * 2.0,
    );
    painter.rect_filled(tag, CORNER_RADIUS, theme::TAG_BACKGROUND);
    painter.galley(tag.min + TAG_PADDING, galley, warning);
}
