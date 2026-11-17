//! The top of the inspector: a card naming the selected stack or image, then how it
//! was shot and, for a stack, its result.

use eframe::egui;
use egui::{RichText, WidgetText};
use egui_phosphor::regular as icons;
use stack_core::{Alignment, CaptureInfo, ImageSize, StackSettings};

use crate::display_text::{format_aperture, format_capture_time, format_exposure};
use crate::result_freshness::Freshness;
use crate::ui::headings;
use crate::ui::info_card;
use crate::ui::stack_settings;
use crate::ui::theme::{self, Palette};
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
    /// Several stacks selected in the library, which the inspector's actions act on.
    Stacks {
        stack_count: usize,
        /// All their frames, included or not.
        frame_count: usize,
        /// How many of them have a result.
        stacked_count: usize,
    },
}

/// How far the selected stack has got towards a result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ResultState {
    /// Has no result, neither from this session nor in the cache.
    NotStacked,
    /// Being stacked right now. The Stack button shows how far it has got.
    Stacking,
    /// Stacked from `stacked_count` frames into an image of `size`, with `settings`.
    Stacked {
        size: ImageSize,
        settings: StackSettings,
        stacked_count: usize,
        /// Whether stacking now would use the same settings and frames.
        freshness: Freshness,
    },
}

/// Shows the card, then one labeled value per line.
pub fn show(ui: &mut egui::Ui, details: &Details) {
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
            result_rows(ui, result, *frame_count);
        }
        Details::Single { name, info } => {
            card(ui, icons::IMAGE, name, info);
            headings::section(ui, "Details");
            capture_rows(ui, info);
        }
        Details::Stacks {
            stack_count,
            frame_count,
            stacked_count,
        } => {
            let title = format!("{stack_count} stacks selected");
            let subtitle = format!("{frame_count} frames · {stacked_count} stacked");
            let text = TwoLineText {
                title: &title,
                subtitle: &subtitle,
            };
            info_card::show(ui, icons::STACK, &text);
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

/// "20", or "18 of 20" when some of a stack's `total` frames are left out.
fn frames_text(count: usize, total: usize) -> String {
    if count == total {
        total.to_string()
    } else {
        format!("{count} of {total}")
    }
}

/// The result's size, and the settings and frames it was made with, which may differ
/// from the current ones. The stack has `frame_count` frames.
fn result_rows(ui: &mut egui::Ui, result: &ResultState, frame_count: usize) {
    let palette = theme::palette(ui.ctx());
    match result {
        ResultState::NotStacked => {
            widgets::labeled_value(ui, "Status", weak(palette, "Not stacked yet"));
        }
        ResultState::Stacking => widgets::labeled_value(ui, "Status", weak(palette, "Stacking…")),
        ResultState::Stacked {
            size,
            settings,
            stacked_count,
            freshness,
        } => {
            if let Some(change) = freshness.change() {
                let status = RichText::new(format!("Out of date: {change}")).color(palette.warning);
                widgets::labeled_value(ui, "Status", status);
            }
            let size = size.to_string();
            let check = widgets::icon_and_text(icons::CHECK_CIRCLE, &size, palette.accent);
            widgets::labeled_value(ui, "Size", check);
            widgets::labeled_value(ui, "Stacked", frames_text(*stacked_count, frame_count));
            let smoothing = stack_settings::smoothing_label(settings.smoothing);
            widgets::labeled_value(ui, "Smoothing", smoothing);
            widgets::labeled_value(ui, "Aligned", alignment_text(settings.alignment));
        }
    }
}

fn alignment_text(alignment: Alignment) -> &'static str {
    match alignment {
        Alignment::Auto => "Yes",
        Alignment::Off => "No",
    }
}

fn weak(palette: &Palette, text: &str) -> WidgetText {
    RichText::new(text).color(palette.text_weak).into()
}
