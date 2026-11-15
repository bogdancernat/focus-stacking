//! The viewer's toolbar: zoom buttons, the Frame / Result / Depth view switch,
//! and whether the shown frame is its quick embedded JPEG or its decoded RAW.
//!
//! The buttons are disabled until M5 adds zoom and view modes.

use eframe::egui;
use egui::{Align, Button, Layout};
use egui_phosphor::regular as icons;

use crate::frame_preview::RawDecode;
use crate::ui::theme;
use crate::ui::widgets;

pub fn show(ui: &mut egui::Ui, raw_decode: Option<&RawDecode>) {
    egui::Panel::top("viewer_toolbar")
        .frame(theme::bar_frame())
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_enabled_ui(false, |ui| {
                    zoom_buttons(ui);
                    ui.separator();
                    view_switch(ui);
                });
                if let Some(raw_decode) = raw_decode {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        raw_status(ui, raw_decode);
                    });
                }
            });
        });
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

fn view_switch(ui: &mut egui::Ui) {
    ui.add(Button::selectable(true, "Frame"));
    ui.add(Button::selectable(false, "Result"));
    ui.add(Button::selectable(false, "Depth"));
}
