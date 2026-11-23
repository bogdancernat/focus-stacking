//! The viewer's grid: the shown folder's stacks side by side, as the library's filter
//! keeps them, to pick them by their thumbnails.

use eframe::egui;
use egui::{Frame, ScrollArea, Vec2};
use egui_phosphor::regular as icons;

use crate::opened_folder::FolderContents;
use crate::scanned_folder::ScannedFolder;
use crate::ui::entry_thumbnails::EntryThumbnails;
use crate::ui::library::{Library, LibraryAction};
use crate::ui::library_groups::{self, LibraryMarks};
use crate::ui::stack_row::{self, StackRow};
use crate::ui::stack_tile;
use crate::ui::widgets;

/// Space between tiles, across and down.
const TILE_GAP: f32 = 8.0;

/// Space between the tiles and the viewer's edges.
const GRID_MARGIN: f32 = 16.0;

/// Shows a tile for each stack the library's filter keeps. Returns what the user asked
/// for on one: a click selects as in the library, a double-click opens the stack.
pub fn show(ui: &mut egui::Ui, library: &Library<'_>) -> Option<LibraryAction> {
    let Some(folder) = library.folder else {
        widgets::empty_state(
            ui,
            icons::SQUARES_FOUR,
            "No folder shown",
            "Pick a folder in the library to see its stacks here",
        );
        return None;
    };
    let FolderContents::Scanned(scanned) = &folder.contents else {
        widgets::empty_state(
            ui,
            icons::SQUARES_FOUR,
            "Reading the folder…",
            "Its stacks show here once it is read",
        );
        return None;
    };
    let marks = library.marks(folder);
    let shown = marks.filter.kept(marks.badges);
    if shown.is_empty() {
        let hint = marks.filter.empty_text();
        widgets::empty_state(ui, icons::SQUARES_FOUR, "No stacks to show", hint);
        return None;
    }
    let thumbnails = EntryThumbnails {
        frames: &folder.thumbnails,
        results: &folder.result_thumbnails,
    };
    let scroll = ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let frame = Frame::new().inner_margin(GRID_MARGIN).show(ui, |ui| {
            let tiles = ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(TILE_GAP);
                let mut action = None;
                for index in shown {
                    if let Some(picked) = tile(ui, scanned, index, &thumbnails, &marks) {
                        action = Some(picked);
                    }
                }
                action
            });
            tiles.inner
        });
        frame.inner
    });
    scroll.inner
}

/// The tile of the stack at `index`. Returns the action the user picked on it, by
/// click, double-click or context menu.
fn tile(
    ui: &mut egui::Ui,
    folder: &ScannedFolder,
    index: usize,
    thumbnails: &EntryThumbnails<'_>,
    marks: &LibraryMarks<'_>,
) -> Option<LibraryAction> {
    let title = stack_row::title_of(folder, index, marks.names);
    let row = StackRow::of(folder, index, &title, thumbnails, marks)?;
    let selection = library_groups::stack_selection(marks, index);
    let response = stack_tile::show(ui, &row, selection);
    let exported = folder.key(index).and_then(|key| marks.exported.get(key));
    let result = marks.results.get(index);
    let menu = stack_row::context_menu(&response, index, &title, result, exported);
    let clicked = if response.double_clicked() {
        Some(LibraryAction::OpenStack(index))
    } else if response.clicked() {
        let click = library_groups::stack_click(ui.input(|input| input.modifiers));
        Some(LibraryAction::SelectStack(index, click))
    } else {
        None
    };
    menu.or(clicked)
}
