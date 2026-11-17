//! The viewer's toolbar: zoom buttons, the Frame / Result / Depth view switch,
//! whether the shown frame is its quick embedded JPEG or its decoded RAW, and a bug
//! icon with the app version and GPU on hover.
//!
//! Result and Depth are enabled once the selected stack has them.

use eframe::egui;
use egui::{
    Align, Button, IntoAtoms, Key, Layout, Modifiers, Rect, RichText, Sense, UiBuilder, Vec2,
};
use egui_phosphor::regular as icons;

use crate::frame_preview::RawDecode;
use crate::stack_result::ResultView;
use crate::ui::about_icon;
use crate::ui::glass::Glass;
use crate::ui::segmented::{self, Segment, SegmentState};
use crate::ui::theme;
use crate::ui::widgets;
use crate::view_mode::ViewMode;

/// A zoom the toolbar sets in one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoomPreset {
    /// The whole image, as large as fits.
    Fit,
    /// 100%: one image pixel per screen pixel.
    ActualPixels,
}

/// Extra space between the bug icon and the toolbar's right end, on top of the
/// toolbar's margin: text and bare icons need more room than buttons to clear the
/// rounded corner.
const RIGHT_TEXT_PADDING: f32 = 10.0;

/// The view modes, in the order of the view switch's segments.
const VIEW_MODES: [ViewMode; 3] = [ViewMode::Frame, ViewMode::Result, ViewMode::Depth];

/// What the user asked for in the toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarAction {
    /// Switch to this view mode.
    Show(ViewMode),
    /// Apply this zoom.
    Zoom(ZoomPreset),
}

/// Shows the toolbar with `shown` selected, offering the modes the selected stack's
/// `result` allows. Returns what the user picked with a button or a shortcut.
pub fn show(
    ui: &mut egui::Ui,
    glass: &mut Glass,
    shown: ViewMode,
    result: Option<ResultView<'_>>,
    raw_decode: Option<&RawDecode>,
    gpu_name: &str,
) -> Option<ToolbarAction> {
    let panel = egui::Panel::top("viewer_toolbar");
    glass.panel(ui, panel, theme::TOOLBAR_MARGIN, |ui| {
        let size = Vec2::new(ui.available_width(), segmented::HEIGHT);
        let (row, _) = ui.allocate_exact_size(size, Sense::hover());
        let left = Layout::left_to_right(Align::Center);
        let zoom = in_row(ui, row, left, zoom_buttons).map(ToolbarAction::Zoom);
        let picked = view_switch(ui, row, shown, result).map(ToolbarAction::Show);
        let right = Layout::right_to_left(Align::Center);
        let inset = row.with_max_x(row.right() - RIGHT_TEXT_PADDING);
        in_row(ui, inset, right, |ui| {
            about_icon::show(ui, gpu_name);
            // The RAW status is about the frame, so it hides with the frame.
            if let (Some(raw_decode), ViewMode::Frame) = (raw_decode, shown) {
                raw_status(ui, raw_decode);
            }
        });
        zoom.or(picked)
    })
}

/// Lays out `add_contents` across `row`, which the toolbar has already taken.
fn in_row<R>(
    ui: &mut egui::Ui,
    row: Rect,
    layout: Layout,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let mut part = ui.new_child(UiBuilder::new().max_rect(row).layout(layout));
    add_contents(&mut part)
}

/// Laid out right to left, so the first widget added is the rightmost.
fn raw_status(ui: &mut egui::Ui, raw_decode: &RawDecode) {
    let palette = theme::palette(ui.ctx());
    let small =
        |glyph, text, color| widgets::icon_and_text_sized(glyph, text, color, theme::SMALL_SIZE);
    match raw_decode {
        // Scrubbing passes through these quickly, so stay quiet to avoid flicker.
        RawDecode::AwaitingEmbedded | RawDecode::Scheduled(_) => {}
        RawDecode::Running => {
            ui.label(
                RichText::new("Decoding RAW…")
                    .small()
                    .color(palette.text_weak),
            );
            ui.spinner();
        }
        RawDecode::Done => {
            ui.label(small(icons::APERTURE, "RAW", palette.text_weak))
                .on_hover_text("Showing the decoded RAW, not the camera's JPEG preview");
        }
        RawDecode::Failed(message) => {
            ui.label(small(icons::WARNING_CIRCLE, "RAW failed", palette.error))
                .on_hover_text(message);
        }
    }
}

fn zoom_buttons(ui: &mut egui::Ui) -> Option<ZoomPreset> {
    let fit = ui
        .add(toolbar_button((widgets::icon(icons::CORNERS_OUT), "Fit")))
        .on_hover_text("Fit the image to the window (F)");
    let actual = ui
        .add(toolbar_button("100%"))
        .on_hover_text("One image pixel per screen pixel (1)");
    // While a stack is being renamed, F and 1 are typed into its name.
    let typing = ui.ctx().text_edit_focused();
    let (fit_key, actual_key) = ui.input_mut(|input| {
        (
            !typing && input.consume_key(Modifiers::NONE, Key::F),
            !typing && input.consume_key(Modifiers::NONE, Key::Num1),
        )
    });
    if fit.clicked() || fit_key {
        Some(ZoomPreset::Fit)
    } else if actual.clicked() || actual_key {
        Some(ZoomPreset::ActualPixels)
    } else {
        None
    }
}

/// A button that shows its frame only under the pointer, as tall as the view switch.
fn toolbar_button<'a>(contents: impl IntoAtoms<'a>) -> Button<'a> {
    Button::new(contents)
        .frame_when_inactive(false)
        .corner_radius(theme::ROW_CORNER_RADIUS)
        .min_size(Vec2::new(0.0, segmented::HEIGHT))
}

/// The Frame / Result / Depth switch, centred in `row`. Returns the mode picked.
fn view_switch(
    ui: &mut egui::Ui,
    row: Rect,
    shown: ViewMode,
    result: Option<ResultView<'_>>,
) -> Option<ViewMode> {
    let has_depth = matches!(result, Some(ResultView::Final { .. } | ResultView::Loading));
    let no_result = result
        .is_none()
        .then_some("Stack the selected stack to see its result");
    let no_depth = (!has_depth).then_some("The depth map appears once stacking finishes");
    let segments = [
        Segment {
            label: "Frame",
            hint: "Show the selected frame (Space)",
            state: segment_state(shown == ViewMode::Frame, None),
        },
        Segment {
            label: "Result",
            hint: "Show the stacked result (Space)",
            state: segment_state(shown == ViewMode::Result, no_result),
        },
        Segment {
            label: "Depth",
            hint: "Show which frame is sharpest where, nearest white (D)",
            state: segment_state(shown == ViewMode::Depth, no_depth),
        },
    ];
    let width = segmented::fit_width(ui, &segments);
    let rect = Rect::from_center_size(row.center(), Vec2::new(width, row.height()));
    let index = segmented::show_at(ui, rect, "view_mode", &segments)?;
    VIEW_MODES.get(index).copied()
}

/// A segment's state: chosen if it is `shown`, else unavailable for the reason given.
fn segment_state(shown: bool, unavailable: Option<&'static str>) -> SegmentState {
    match (shown, unavailable) {
        (true, _) => SegmentState::Chosen,
        (false, Some(reason)) => SegmentState::Unavailable(reason),
        (false, None) => SegmentState::Available,
    }
}
