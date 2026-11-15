//! The viewer's toolbar: zoom buttons, the Frame / Result / Depth view switch,
//! and whether the shown frame is its quick embedded JPEG or its decoded RAW.
//!
//! Result and Depth are enabled once the selected stack has them.

use eframe::egui;
use egui::{Align, Button, Key, Layout, Modifiers};
use egui_phosphor::regular as icons;

use crate::frame_preview::RawDecode;
use crate::stack_result::ResultView;
use crate::ui::glass::Glass;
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
) -> Option<ToolbarAction> {
    let panel = egui::Panel::top("viewer_toolbar");
    glass.panel(ui, panel, theme::TOOLBAR_MARGIN, |ui| {
        ui.horizontal(|ui| {
            let zoom = zoom_buttons(ui).map(ToolbarAction::Zoom);
            ui.separator();
            let picked = view_switch(ui, shown, result).map(ToolbarAction::Show);
            // The RAW status is about the frame, so it hides with the frame.
            if let (Some(raw_decode), ViewMode::Frame) = (raw_decode, shown) {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    raw_status(ui, raw_decode);
                });
            }
            zoom.or(picked)
        })
        .inner
    })
}

/// Laid out right to left, so the first widget added is the rightmost.
fn raw_status(ui: &mut egui::Ui, raw_decode: &RawDecode) {
    match raw_decode {
        // Scrubbing passes through these quickly, so stay quiet to avoid flicker.
        RawDecode::AwaitingEmbedded | RawDecode::Scheduled(_) => {}
        RawDecode::Running => {
            ui.weak("Decoding RAW…");
            ui.spinner();
        }
        RawDecode::Done => {
            ui.label(widgets::icon_and_text(
                icons::APERTURE,
                "RAW",
                theme::TEXT_WEAK,
            ));
        }
        RawDecode::Failed(message) => {
            let text = widgets::icon_and_text(icons::WARNING_CIRCLE, "RAW failed", theme::ERROR);
            ui.label(text).on_hover_text(message);
        }
    }
}

fn zoom_buttons(ui: &mut egui::Ui) -> Option<ZoomPreset> {
    let fit = ui
        .add(Button::new((widgets::icon(icons::CORNERS_OUT), "Fit")))
        .on_hover_text("Fit the image to the window (F)");
    let actual = ui
        .add(Button::new("100%"))
        .on_hover_text("One image pixel per screen pixel (1)");
    let (fit_key, actual_key) = ui.input_mut(|input| {
        (
            input.consume_key(Modifiers::NONE, Key::F),
            input.consume_key(Modifiers::NONE, Key::Num1),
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

fn view_switch(
    ui: &mut egui::Ui,
    shown: ViewMode,
    result: Option<ResultView<'_>>,
) -> Option<ViewMode> {
    let frame = ui
        .add(Button::selectable(shown == ViewMode::Frame, "Frame"))
        .on_hover_text("Show the selected frame (Space)");
    let result_button = ui
        .add_enabled(
            result.is_some(),
            Button::selectable(shown == ViewMode::Result, "Result"),
        )
        .on_hover_text("Show the stacked result (Space)")
        .on_disabled_hover_text("Stack the selected stack to see its result");
    let has_depth = matches!(result, Some(ResultView::Final { .. } | ResultView::Loading));
    let depth_button = ui
        .add_enabled(
            has_depth,
            Button::selectable(shown == ViewMode::Depth, "Depth"),
        )
        .on_hover_text("Show which frame is sharpest where, nearest white (D)")
        .on_disabled_hover_text("The depth map appears once stacking finishes");

    if frame.clicked() {
        Some(ViewMode::Frame)
    } else if result_button.clicked() {
        Some(ViewMode::Result)
    } else if depth_button.clicked() {
        Some(ViewMode::Depth)
    } else {
        None
    }
}
