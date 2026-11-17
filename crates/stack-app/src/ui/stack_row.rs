//! One stack in the library: its row, and the menu it opens on a right-click.

use eframe::egui;
use egui::Sense;
use egui_phosphor::regular as icons;
use stack_core::{FocusStack, ShotNumber};

use crate::stack_result::StackResult;
use crate::thumbnails::Thumbnails;
use crate::ui::library::LibraryAction;
use crate::ui::library_row::{self, RowSelection};
use crate::ui::result_badge;
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::ui::widgets;

/// The right-click menu of the stack at `index`, offering to remove its `result` if it
/// has one. Returns the action picked from it, if any.
pub fn context_menu(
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

/// What a stack's row in the library shows.
pub struct StackRow<'a> {
    /// The stack's number, counting from 1.
    pub number: usize,
    pub stack: &'a FocusStack,
    /// How many of its frames are left in for stacking.
    pub included: usize,
    pub result: Option<&'a StackResult>,
}

/// One stack: its first frame's thumbnail, marked once the stack has a result, and its title.
pub fn show(
    ui: &mut egui::Ui,
    row: &StackRow<'_>,
    thumbnails: &Thumbnails,
    selection: RowSelection,
) -> egui::Response {
    let stack = row.stack;
    let first_frame = stack.frames.first();
    let thumbnail = first_frame.and_then(|frame| thumbnails.get(&frame.path));
    library_row::show(ui, selection, |ui| {
        let size = theme::LIBRARY_THUMBNAIL_SIZE;
        let slot = thumbnail_view::show(ui, thumbnail, size, Sense::hover()).rect;
        if row.result.is_some() {
            result_badge::paint(ui.painter(), slot);
        }
        let frame_count = stack.frames.len();
        let title = if row.included == frame_count {
            format!("Stack {} · {frame_count} frames", row.number)
        } else {
            format!(
                "Stack {} · {} of {frame_count} frames",
                row.number, row.included
            )
        };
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
