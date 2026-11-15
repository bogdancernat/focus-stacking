//! The viewer's toolbar: zoom buttons, the Frame / Result / Depth view switch,
//! and whether the shown frame is its quick embedded JPEG or its decoded RAW.
//!
//! Zoom and the depth view are disabled until tasks 5.5 and 5.6.

use eframe::egui;
use egui::{Align, Button, Layout};
use egui_phosphor::regular as icons;

use crate::frame_preview::RawDecode;
use crate::ui::theme;
use crate::ui::widgets;
use crate::view_mode::ViewMode;

/// Shows the toolbar with `shown` selected. `has_result` enables the Result mode.
/// Returns a mode the user picked with a button.
pub fn show(
    ui: &mut egui::Ui,
    shown: ViewMode,
    has_result: bool,
    raw_decode: Option<&RawDecode>,
) -> Option<ViewMode> {
    egui::Panel::top("viewer_toolbar")
        .frame(theme::bar_frame())
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_enabled_ui(false, zoom_buttons);
                ui.separator();
                let picked = view_switch(ui, shown, has_result);
                // The RAW status is about the frame, so it hides with the frame.
                if let (Some(raw_decode), ViewMode::Frame) = (raw_decode, shown) {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        raw_status(ui, raw_decode);
                    });
                }
                picked
            })
            .inner
        })
        .inner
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

fn zoom_buttons(ui: &mut egui::Ui) {
    ui.add(Button::new((widgets::icon(icons::CORNERS_OUT), "Fit")));
    ui.add(Button::new("100%"));
}

fn view_switch(ui: &mut egui::Ui, shown: ViewMode, has_result: bool) -> Option<ViewMode> {
    let frame = ui
        .add(Button::selectable(shown == ViewMode::Frame, "Frame"))
        .on_hover_text("Show the selected frame (Space)");
    let result = ui
        .add_enabled(
            has_result,
            Button::selectable(shown == ViewMode::Result, "Result"),
        )
        .on_hover_text("Show the stacked result (Space)")
        .on_disabled_hover_text("Stack the selected stack to see its result");
    ui.add_enabled(false, Button::selectable(false, "Depth"));

    if frame.clicked() {
        Some(ViewMode::Frame)
    } else if result.clicked() {
        Some(ViewMode::Result)
    } else {
        None
    }
}
