//! The top of the inspector: a card naming the selected stack or image, then how it
//! was shot and, for a stack, its result (see `result_rows`).

use eframe::egui;
use egui_phosphor::regular as icons;
use stack_core::CaptureInfo;

use crate::display_text::{format_aperture, format_capture_time, format_exposure, frames_text};
use crate::ui::headings;
use crate::ui::info_card;
use crate::ui::result_rows::{self, ResultRowsAction, ResultState};
use crate::ui::two_line_text::TwoLineText;
use crate::ui::widgets;

/// What the inspector knows about the selected library entry.
pub enum Details {
    /// A focus stack, described by its first frame.
    Stack {
        /// Its name, or "Stack 3".
        title: String,
        frame_count: usize,
        /// How many of its frames are left in for stacking.
        included_count: usize,
        info: CaptureInfo,
        result: ResultState,
    },
    /// A single image.
    Single { name: String, info: CaptureInfo },
    /// Several single images selected in the library.
    Singles {
        count: usize,
        /// When the first of them was taken.
        since: Option<String>,
    },
    /// Several stacks selected in the library, which the inspector's actions act on.
    Stacks {
        stack_count: usize,
        /// All their frames, included or not.
        frame_count: usize,
        /// How many of them have a result.
        stacked_count: usize,
        /// How many of them have a result saved in a file that still holds it.
        exported_count: usize,
    },
}

/// Shows the card, then one labeled value per line. Returns what the user asked for,
/// if anything.
pub fn show(ui: &mut egui::Ui, details: &Details) -> Option<ResultRowsAction> {
    match details {
        Details::Stack {
            title,
            frame_count,
            included_count,
            info,
            result,
        } => {
            card(ui, icons::STACK, title, info);
            headings::section(ui, "Details");
            widgets::labeled_value(ui, "Frames", frames_text(*included_count, *frame_count));
            capture_rows(ui, info);
            headings::section(ui, "Result");
            result_rows::show(ui, result, *frame_count)
        }
        Details::Single { name, info } => {
            card(ui, icons::IMAGE, name, info);
            headings::section(ui, "Details");
            capture_rows(ui, info);
            None
        }
        Details::Singles { count, since } => {
            let title = format!("{count} images selected");
            let subtitle = since
                .as_ref()
                .map_or_else(String::new, |since| format!("From {since}"));
            let text = TwoLineText {
                title: &title,
                subtitle: &subtitle,
            };
            info_card::show(ui, icons::IMAGES, &text);
            None
        }
        Details::Stacks {
            stack_count,
            frame_count,
            stacked_count,
            exported_count,
        } => {
            let title = format!("{stack_count} stacks selected");
            let subtitle = format!(
                "{frame_count} frames · {stacked_count} stacked · {exported_count} exported"
            );
            let text = TwoLineText {
                title: &title,
                subtitle: &subtitle,
            };
            info_card::show(ui, icons::STACK, &text);
            None
        }
    }
}

/// A card with `glyph`, `title` and when the frame described by `info` was taken.
fn card(ui: &mut egui::Ui, glyph: &str, title: &str, info: &CaptureInfo) {
    let taken = format_capture_time(info.capture_time);
    let text = TwoLineText {
        title,
        subtitle: &taken,
    };
    info_card::show(ui, glyph, &text);
}

/// What the frame was taken with, and its exposure. Anything the camera did not
/// record is left out.
fn capture_rows(ui: &mut egui::Ui, info: &CaptureInfo) {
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
        widgets::labeled_value(ui, "Aperture", format_aperture(f_number));
    }
    if let Some(iso) = info.iso {
        widgets::labeled_value(ui, "ISO", iso.to_string());
    }
}
