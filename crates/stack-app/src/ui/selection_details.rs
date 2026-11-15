//! The inspector's Details section: the selected stack or image, and how it was shot.

use eframe::egui;
use egui::{RichText, WidgetText};
use egui_phosphor::regular as icons;
use stack_core::{Alignment, BlendMethod, CaptureInfo, ImageSize, StackSettings};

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
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ResultState {
    /// Has no result, neither from this session nor in the cache.
    NotStacked,
    /// Being stacked right now. The Stack button shows how far it has got.
    Stacking,
    /// Stacked into an image of `size`, with `settings`.
    Stacked {
        size: ImageSize,
        settings: StackSettings,
    },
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
            result_rows(ui, result);
        }
        Details::Single { name, info } => {
            widgets::labeled_value(ui, "File", name.as_str());
            capture_rows(ui, info);
        }
    }
}

/// When and with what the frame was taken, and its exposure. Anything the camera did
/// not record is left out.
fn capture_rows(ui: &mut egui::Ui, info: &CaptureInfo) {
    widgets::labeled_value(ui, "Taken", format_capture_time(info.capture_time));
    // The model alone names the camera; the maker is the fallback.
    if let Some(camera) = info.model.as_ref().or(info.make.as_ref()) {
        widgets::labeled_value(ui, "Camera", camera.as_str());
    }
    if let Some(lens) = &info.lens {
        widgets::labeled_value(ui, "Lens", lens.as_str());
    }
    if let Some(focal_length) = info.focal_length_mm {
        widgets::labeled_value(ui, "Focal length", format!("{focal_length:.0} mm"));
    }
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

/// The result's size, and the settings it was made with, which may differ from the
/// inspector's current ones.
fn result_rows(ui: &mut egui::Ui, result: &ResultState) {
    match result {
        ResultState::NotStacked => widgets::labeled_value(ui, "Result", weak("Not stacked yet")),
        ResultState::Stacking => widgets::labeled_value(ui, "Result", weak("Stacking…")),
        ResultState::Stacked { size, settings } => {
            let size = size.to_string();
            let check = widgets::icon_and_text(icons::CHECK_CIRCLE, &size, theme::ACCENT);
            widgets::labeled_value(ui, "Result", check);
            widgets::labeled_value(ui, "Method", method_text(settings));
            widgets::labeled_value(ui, "Aligned", alignment_text(settings.alignment));
        }
    }
}

/// The blend method, with the blur for the weighted average, the only method it changes.
fn method_text(settings: &StackSettings) -> String {
    match settings.blend {
        BlendMethod::Pyramid => "Pyramid".to_owned(),
        BlendMethod::WeightedAverage => {
            format!("Weighted, blur {:.1} px", settings.focus.blur_sigma)
        }
    }
}

fn alignment_text(alignment: Alignment) -> &'static str {
    match alignment {
        Alignment::Auto => "Yes",
        Alignment::Off => "No",
    }
}

fn weak(text: &str) -> WidgetText {
    RichText::new(text).color(theme::TEXT_WEAK).into()
}
