//! The library's grouped file list: focus stacks, single images and unreadable files.

use eframe::egui;
use egui::{ScrollArea, Sense};
use egui_phosphor::regular as icons;
use stack_core::{FocusStack, Frame, ShotNumber, UnreadableFile};

use crate::display_text::{display_name, error_message};
use crate::scanned_folder::ScannedFolder;
use crate::selection::Selection;
use crate::stack_result::{StackResult, StackResults};
use crate::thumbnails::Thumbnails;
use crate::ui::library::LibraryAction;
use crate::ui::library_row::{self, RowSelection};
use crate::ui::result_badge;
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::ui::widgets;

/// Shows the stacks, single images and unreadable files.
/// Returns what the user asked for with a click or a context menu, if anything.
pub fn show(
    ui: &mut egui::Ui,
    folder: &ScannedFolder,
    thumbnails: &Thumbnails,
    selection: Option<Selection>,
    results: &StackResults,
) -> Option<LibraryAction> {
    let scroll = ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let groups = &folder.groups;
        let stack = stacks_section(ui, &groups.stacks, thumbnails, selection, results);
        let single = singles_section(ui, &groups.singles, thumbnails, selection);
        if !folder.unreadable.is_empty() {
            unreadable_section(ui, &folder.unreadable);
        }
        stack.or(single.map(LibraryAction::SelectSingle))
    });
    scroll.inner
}

/// Shows the stacks. Returns the action the user picked on one, by click or context menu.
fn stacks_section(
    ui: &mut egui::Ui,
    stacks: &[FocusStack],
    thumbnails: &Thumbnails,
    selection: Option<Selection>,
    results: &StackResults,
) -> Option<LibraryAction> {
    widgets::section_heading(ui, &format!("Stacks ({})", stacks.len()));
    if stacks.is_empty() {
        ui.weak("No focus-bracketed frames in this folder.");
        return None;
    }
    let mut action = None;
    for (index, stack) in stacks.iter().enumerate() {
        let row = match selection {
            Some(Selection::StackFrame { stack, .. }) if stack == index => RowSelection::Selected,
            _ => RowSelection::NotSelected,
        };
        let result = results.get(index);
        let response = stack_row(ui, index + 1, stack, thumbnails, row, result);
        if response.clicked() {
            action = Some(LibraryAction::SelectStack(index));
        }
        if let Some(picked) = stack_context_menu(&response, index, result) {
            action = Some(picked);
        }
    }
    action
}

/// The right-click menu of the stack at `index`, offering to remove its `result` if it
/// has one. Returns the action picked from it, if any.
fn stack_context_menu(
    response: &egui::Response,
    index: usize,
    result: Option<&StackResult>,
) -> Option<LibraryAction> {
    let mut picked = None;
    response.context_menu(|ui| {
        if result.is_some() {
            let label = widgets::icon_and_text(icons::ERASER, "Remove Result", theme::TEXT);
            if ui
                .button(label)
                .on_hover_text("Delete the stacked image. The frames stay.")
                .clicked()
            {
                picked = Some(LibraryAction::RemoveResult(index));
                ui.close();
            }
            ui.separator();
        }
        let label = widgets::icon_and_text(icons::TRASH, "Move to Trash…", theme::ERROR);
        if ui.button(label).clicked() {
            picked = Some(LibraryAction::DeleteStack(index));
            ui.close();
        }
    });
    picked
}

/// One stack: its first frame's thumbnail, marked once the stack has a `result`, and its title.
fn stack_row(
    ui: &mut egui::Ui,
    number: usize,
    stack: &FocusStack,
    thumbnails: &Thumbnails,
    selection: RowSelection,
    result: Option<&StackResult>,
) -> egui::Response {
    let first_frame = stack.frames.first();
    let thumbnail = first_frame.and_then(|frame| thumbnails.get(&frame.path));
    library_row::show(ui, selection, |ui| {
        let size = theme::LIBRARY_THUMBNAIL_SIZE;
        let slot = thumbnail_view::show(ui, thumbnail, size, Sense::hover()).rect;
        if result.is_some() {
            result_badge::paint(ui.painter(), slot);
        }
        let title = format!("Stack {number} · {} frames", stack.frames.len());
        ui.label(widgets::icon_and_text(icons::STACK, &title, theme::TEXT));
        if let Some(first_shot) = stack.first_shot().filter(|shot| shot.0 > 1) {
            missing_start_badge(ui, first_shot);
        }
    })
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

/// Shows the single images. Returns the index of one the user clicked.
fn singles_section(
    ui: &mut egui::Ui,
    singles: &[Frame],
    thumbnails: &Thumbnails,
    selection: Option<Selection>,
) -> Option<usize> {
    widgets::section_heading(ui, &format!("Single images ({})", singles.len()));
    if singles.is_empty() {
        ui.weak("None");
        return None;
    }
    let mut clicked = None;
    for (index, frame) in singles.iter().enumerate() {
        let row = match selection {
            Some(Selection::Single(selected)) if selected == index => RowSelection::Selected,
            _ => RowSelection::NotSelected,
        };
        if single_row(ui, frame, thumbnails, row).clicked() {
            clicked = Some(index);
        }
    }
    clicked
}

fn single_row(
    ui: &mut egui::Ui,
    frame: &Frame,
    thumbnails: &Thumbnails,
    selection: RowSelection,
) -> egui::Response {
    library_row::show(ui, selection, |ui| {
        let thumbnail = thumbnails.get(&frame.path);
        thumbnail_view::show(ui, thumbnail, theme::LIBRARY_THUMBNAIL_SIZE, Sense::hover());
        let name = display_name(&frame.path);
        ui.label(widgets::icon_and_text(icons::IMAGE, &name, theme::TEXT));
    })
}

fn unreadable_section(ui: &mut egui::Ui, files: &[UnreadableFile]) {
    widgets::section_heading(ui, &format!("Unreadable files ({})", files.len()));
    for file in files {
        let name = display_name(&file.path);
        ui.label(widgets::icon_and_text(icons::FILE_X, &name, theme::ERROR))
            .on_hover_text(error_message(&file.error));
    }
}
