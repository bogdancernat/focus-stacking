//! The inspector's Details section: the selected stack or image, and how it was shot.

use eframe::egui;
use egui::{RichText, WidgetText};
use egui_phosphor::regular as icons;
use stack_core::{CaptureInfo, ImageSize};

use crate::display_text::{format_capture_time, format_exposure};
use crate::ui::theme;
use crate::ui::widgets;

/// What the inspector knows about the selected library entry.
pub enum Details {
    /// A focus stack, described by its first frame.
    Stack {
        frame_count: usize,
        info: CaptureInfo,
        result: ResultState,
    },
    /// A single image.
    Single { name: String, info: CaptureInfo },
}

/// How far the selected stack has got towards a result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultState {
    /// Not stacked since the folder was opened.
    NotStacked,
    /// Being stacked right now. The Stack button shows how far it has got.
    Stacking,
    /// Stacked into an image of this size.
    Stacked(ImageSize),
}

/// Shows the section, one labeled value per line.
pub fn show(ui: &mut egui::Ui, details: &Details) {
    widgets::section_heading(ui, "Details");
    match details {
        Details::Stack {
            frame_count,
            info,
            result,
        } => {
            widgets::labeled_value(ui, "Frames", frame_count.to_string());
            capture_rows(ui, info);
            widgets::labeled_value(ui, "Result", result_text(*result));
        }
        Details::Single { name, info } => {
            widgets::labeled_value(ui, "File", name.as_str());
            capture_rows(ui, info);
        }
    }
}

/// When the frame was taken and its exposure. Settings the camera did not record are left out.
fn capture_rows(ui: &mut egui::Ui, info: &CaptureInfo) {
    widgets::labeled_value(ui, "Taken", format_capture_time(info.capture_time));
    if let Some(exposure) = info.exposure_time {
        widgets::labeled_value(ui, "Shutter", format_exposure(exposure));
    }
    if let Some(f_number) = info.f_number {
        widgets::labeled_value(ui, "Aperture", format!("f/{f_number:.1}"));
    }
    if let Some(iso) = info.iso {
        widgets::labeled_value(ui, "ISO", iso.to_string());
    }
}

fn result_text(result: ResultState) -> WidgetText {
    match result {
        ResultState::NotStacked => weak("Not stacked yet"),
        ResultState::Stacking => weak("Stacking…"),
        ResultState::Stacked(size) => {
            let text = size.to_string();
            widgets::icon_and_text(icons::CHECK_CIRCLE, &text, theme::ACCENT).into()
        }
    }
}

fn weak(text: &str) -> WidgetText {
    RichText::new(text).color(theme::TEXT_WEAK).into()
}
