//! The library's grouped file list: focus stacks, single images and unreadable files.

use std::time::Duration;

use eframe::egui;
use egui::{RichText, ScrollArea};
use egui_phosphor::regular as icons;
use stack_core::{CaptureInfo, FocusStack, Frame, ShotNumber, UnreadableFile};

use crate::opened_folder::{self, ScannedFolder};
use crate::ui::theme;
use crate::ui::widgets;

/// Exposure times within this fraction of `1/N` seconds are shown as `1/N`.
/// Cameras store fast shutter speeds as exact fractions, so a small margin is enough.
const RECIPROCAL_TOLERANCE: f64 = 0.05;

pub fn show(ui: &mut egui::Ui, folder: &ScannedFolder) {
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        stacks_section(ui, &folder.groups.stacks);
        singles_section(ui, &folder.groups.singles);
        if !folder.unreadable.is_empty() {
            unreadable_section(ui, &folder.unreadable);
        }
    });
}

fn stacks_section(ui: &mut egui::Ui, stacks: &[FocusStack]) {
    widgets::section_heading(ui, &format!("Stacks ({})", stacks.len()));
    if stacks.is_empty() {
        ui.weak("No focus-bracketed frames in this folder.");
        return;
    }
    for (index, stack) in stacks.iter().enumerate() {
        stack_row(ui, index + 1, stack);
    }
}

fn stack_row(ui: &mut egui::Ui, number: usize, stack: &FocusStack) {
    let Some(first_frame) = stack.frames.first() else {
        return;
    };
    ui.horizontal(|ui| {
        let title = format!("Stack {number} · {} frames", stack.frames.len());
        ui.label(widgets::icon_and_text(icons::STACK, &title, theme::TEXT));
        if let Some(first_shot) = stack.first_shot().filter(|shot| shot.0 > 1) {
            missing_start_badge(ui, first_shot);
        }
    });
    capture_summary(ui, &first_frame.info);
    ui.add_space(theme::SECTION_GAP_BELOW);
}

/// A warning icon for a stack whose first frames are missing, e.g. deleted on the camera.
fn missing_start_badge(ui: &mut egui::Ui, first_shot: ShotNumber) {
    let hint = format!(
        "Starts at shot {}: earlier frames of this sequence are missing.",
        first_shot.0
    );
    ui.label(widgets::icon(icons::WARNING).color(theme::WARNING))
        .on_hover_text(hint);
}

fn singles_section(ui: &mut egui::Ui, singles: &[Frame]) {
    widgets::section_heading(ui, &format!("Single images ({})", singles.len()));
    if singles.is_empty() {
        ui.weak("None");
        return;
    }
    for frame in singles {
        let name = opened_folder::display_name(&frame.path);
        ui.label(widgets::icon_and_text(icons::IMAGE, &name, theme::TEXT));
        capture_summary(ui, &frame.info);
        ui.add_space(theme::SECTION_GAP_BELOW);
    }
}

fn unreadable_section(ui: &mut egui::Ui, files: &[UnreadableFile]) {
    widgets::section_heading(ui, &format!("Unreadable files ({})", files.len()));
    for file in files {
        let name = opened_folder::display_name(&file.path);
        ui.label(widgets::icon_and_text(icons::FILE_X, &name, theme::ERROR))
            .on_hover_text(opened_folder::error_message(&file.error));
    }
}

/// One small line with the capture time and exposure settings.
fn capture_summary(ui: &mut egui::Ui, info: &CaptureInfo) {
    let mut parts = vec![info.capture_time.to_string()];
    parts.extend(info.exposure_time.map(format_exposure));
    parts.extend(info.f_number.map(|f_number| format!("f/{f_number:.1}")));
    parts.extend(info.iso.map(|iso| format!("ISO {iso}")));

    let text = RichText::new(parts.join(" · "))
        .size(theme::SMALL_SIZE)
        .color(theme::TEXT_WEAK);
    ui.label(text);
}

/// Formats a shutter speed the way cameras show it: `1/250 s`, or `0.6 s` and `2.0 s`.
fn format_exposure(exposure: Duration) -> String {
    let seconds = exposure.as_secs_f64();
    let reciprocal = (1.0 / seconds).round();
    let is_fraction = (seconds * reciprocal - 1.0).abs() < RECIPROCAL_TOLERANCE;
    if seconds < 1.0 && is_fraction {
        format!("1/{reciprocal} s")
    } else {
        format!("{seconds:.1} s")
    }
}
