//! The library's grouped file list: focus stacks, single images and unreadable files.

use eframe::egui;
use egui::{ScrollArea, Sense};
use egui_phosphor::regular as icons;
use stack_core::{Frame, UnreadableFile};

use crate::display_text::{display_name, error_message};
use crate::scanned_folder::ScannedFolder;
use crate::selected_stacks::{SelectedStacks, StackClick};
use crate::selection::Selection;
use crate::stack_result::StackResults;
use crate::thumbnails::Thumbnails;
use crate::ui::library::LibraryAction;
use crate::ui::library_row::{self, RowSelection};
use crate::ui::stack_row;
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::ui::widgets;

/// What is selected in the library.
pub struct LibrarySelection<'a> {
    /// The entry the viewer shows.
    pub shown: Option<Selection>,
    /// The selected stacks, lit in the list.
    pub stacks: &'a SelectedStacks,
}

/// Shows the stacks, single images and unreadable files.
/// Returns what the user asked for with a click or a context menu, if anything.
pub fn show(
    ui: &mut egui::Ui,
    folder: &ScannedFolder,
    thumbnails: &Thumbnails,
    selection: &LibrarySelection<'_>,
    results: &StackResults,
) -> Option<LibraryAction> {
    let scroll = ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let groups = &folder.groups;
        let stack = stacks_section(ui, folder, thumbnails, selection.stacks, results);
        let single = singles_section(ui, &groups.singles, thumbnails, selection.shown);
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
    folder: &ScannedFolder,
    thumbnails: &Thumbnails,
    selected: &SelectedStacks,
    results: &StackResults,
) -> Option<LibraryAction> {
    let stacks = &folder.groups.stacks;
    widgets::section_heading(ui, &format!("Stacks ({})", stacks.len()));
    if stacks.is_empty() {
        ui.weak("No focus-bracketed frames in this folder.");
        return None;
    }
    let mut action = None;
    for (index, stack) in stacks.iter().enumerate() {
        let row = if selected.contains(index) {
            RowSelection::Selected
        } else {
            RowSelection::NotSelected
        };
        let result = results.get(index);
        let included = folder
            .excluded(index)
            .map_or(stack.frames.len(), |excluded| {
                excluded.included_count(stack.frames.len())
            });
        let row_contents = stack_row::StackRow {
            number: index + 1,
            stack,
            included,
            result,
        };
        let response = stack_row::show(ui, &row_contents, thumbnails, row);
        if response.clicked() {
            let click = stack_click(ui.input(|input| input.modifiers));
            action = Some(LibraryAction::SelectStack(index, click));
        }
        if let Some(picked) = stack_row::context_menu(&response, index, result) {
            action = Some(picked);
        }
    }
    action
}

/// What a click with `modifiers` held does to the selected stacks, as in Finder.
fn stack_click(modifiers: egui::Modifiers) -> StackClick {
    if modifiers.command {
        StackClick::Toggle
    } else if modifiers.shift {
        StackClick::Range
    } else {
        StackClick::Only
    }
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
