//! The library's grouped file list: focus stacks, single images and unreadable files.

use std::time::Duration;

use eframe::egui;
use egui::{Color32, RichText, ScrollArea, Sense, Shape};
use egui_phosphor::regular as icons;
use stack_core::{CaptureInfo, FocusStack, Frame, ShotNumber, UnreadableFile};

use crate::display_text::{display_name, error_message};
use crate::scanned_folder::ScannedFolder;
use crate::thumbnails::Thumbnails;
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::ui::widgets;

/// Exposure times within this fraction of `1/N` seconds are shown as `1/N`.
/// Cameras store fast shutter speeds as exact fractions, so a small margin is enough.
const RECIPROCAL_TOLERANCE: f64 = 0.05;

/// Whether a library entry is the selected one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RowSelection {
    Selected,
    NotSelected,
}

/// Shows the stacks, single images and unreadable files.
/// Returns the index of a stack the user clicked.
pub fn show(
    ui: &mut egui::Ui,
    folder: &ScannedFolder,
    thumbnails: &Thumbnails,
    selected_stack: Option<usize>,
) -> Option<usize> {
    let scroll = ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let clicked = stacks_section(ui, &folder.groups.stacks, thumbnails, selected_stack);
        singles_section(ui, &folder.groups.singles, thumbnails);
        if !folder.unreadable.is_empty() {
            unreadable_section(ui, &folder.unreadable);
        }
        clicked
    });
    scroll.inner
}

fn stacks_section(
    ui: &mut egui::Ui,
    stacks: &[FocusStack],
    thumbnails: &Thumbnails,
    selected_stack: Option<usize>,
) -> Option<usize> {
    widgets::section_heading(ui, &format!("Stacks ({})", stacks.len()));
    if stacks.is_empty() {
        ui.weak("No focus-bracketed frames in this folder.");
        return None;
    }
    let mut clicked = None;
    for (index, stack) in stacks.iter().enumerate() {
        let selection = if selected_stack == Some(index) {
            RowSelection::Selected
        } else {
            RowSelection::NotSelected
        };
        if stack_row(ui, index + 1, stack, thumbnails, selection).clicked() {
            clicked = Some(index);
        }
    }
    clicked
}

fn stack_row(
    ui: &mut egui::Ui,
    number: usize,
    stack: &FocusStack,
    thumbnails: &Thumbnails,
    selection: RowSelection,
) -> egui::Response {
    let first_frame = stack.frames.first();
    let thumbnail = first_frame.and_then(|frame| thumbnails.get(&frame.path));
    selectable_row(ui, selection, |ui| {
        thumbnail_view::show(ui, thumbnail, theme::LIBRARY_THUMBNAIL_SIZE);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let title = format!("Stack {number} · {} frames", stack.frames.len());
                ui.label(widgets::icon_and_text(icons::STACK, &title, theme::TEXT));
                if let Some(first_shot) = stack.first_shot().filter(|shot| shot.0 > 1) {
                    missing_start_badge(ui, first_shot);
                }
            });
            if let Some(frame) = first_frame {
                capture_summary(ui, &frame.info);
            }
        });
    })
}

/// Lays out a library entry in a row, with a clickable highlight behind it.
fn selectable_row(
    ui: &mut egui::Ui,
    selection: RowSelection,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    // The highlight's size is known only after layout, so reserve its place behind the contents.
    let background = ui.painter().add(Shape::Noop);
    let contents = ui.horizontal(add_contents).response;
    let rect = contents.rect.expand(theme::ROW_PADDING);
    let response = ui.interact(rect, contents.id.with("row"), Sense::click());

    let fill = match selection {
        RowSelection::Selected => theme::SELECTION_FILL,
        RowSelection::NotSelected if response.hovered() => theme::ROW_HOVER_FILL,
        RowSelection::NotSelected => Color32::TRANSPARENT,
    };
    let highlight = Shape::rect_filled(rect, theme::THUMBNAIL_CORNER_RADIUS, fill);
    ui.painter().set(background, highlight);
    // Keeps neighbouring highlights from touching.
    ui.add_space(theme::ROW_PADDING);
    response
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

fn singles_section(ui: &mut egui::Ui, singles: &[Frame], thumbnails: &Thumbnails) {
    widgets::section_heading(ui, &format!("Single images ({})", singles.len()));
    if singles.is_empty() {
        ui.weak("None");
        return;
    }
    for frame in singles {
        ui.horizontal(|ui| {
            let thumbnail = thumbnails.get(&frame.path);
            thumbnail_view::show(ui, thumbnail, theme::LIBRARY_THUMBNAIL_SIZE);
            ui.vertical(|ui| {
                let name = display_name(&frame.path);
                ui.label(widgets::icon_and_text(icons::IMAGE, &name, theme::TEXT));
                capture_summary(ui, &frame.info);
            });
        });
        ui.add_space(theme::ROW_PADDING);
    }
}

fn unreadable_section(ui: &mut egui::Ui, files: &[UnreadableFile]) {
    widgets::section_heading(ui, &format!("Unreadable files ({})", files.len()));
    for file in files {
        let name = display_name(&file.path);
        ui.label(widgets::icon_and_text(icons::FILE_X, &name, theme::ERROR))
            .on_hover_text(error_message(&file.error));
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
