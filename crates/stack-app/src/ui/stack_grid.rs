//! The viewer's grid: the shown folder's stacks side by side, as the library's filter
//! keeps them, to pick them by their thumbnails, with the mouse or the keyboard.

use eframe::egui;
use egui::{Frame, ScrollArea, Vec2};
use egui_phosphor::regular as icons;

use crate::opened_folder::FolderContents;
use crate::scanned_folder::ScannedFolder;
use crate::selected_entries::EntryClick;
use crate::selection::Selection;
use crate::tile_size::TileSize;
use crate::ui::entry_thumbnails::EntryThumbnails;
use crate::ui::grid_keys::GridKey;
use crate::ui::library::{Library, LibraryAction};
use crate::ui::library_groups::{self, LibraryMarks};
use crate::ui::stack_row::{self, StackRow};
use crate::ui::stack_tile;
use crate::ui::widgets;

/// Space between tiles, across and down.
const TILE_GAP: f32 = 8.0;

/// Space between the tiles and the viewer's edges.
const GRID_MARGIN: f32 = 16.0;

/// Shows a tile of `size` for each stack the library's filter keeps. Returns what the
/// user asked for on one: a click selects as in the library, a double-click opens the
/// stack. The arrow keys and Return do the same from the keyboard.
pub fn show(ui: &mut egui::Ui, library: &Library<'_>, size: TileSize) -> Option<LibraryAction> {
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
    let shown_stack = match marks.shown {
        Some(Selection::StackFrame { stack, .. }) => Some(stack),
        _ => None,
    };
    let scroll = ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let frame = Frame::new().inner_margin(GRID_MARGIN).show(ui, |ui| {
            let columns = columns_across(ui.available_width(), size);
            let keyed =
                GridKey::pressed(ui).and_then(|key| key_action(key, &shown, shown_stack, columns));
            let keyed_to = match keyed {
                Some(LibraryAction::SelectStack(stack, _)) => Some(stack),
                _ => None,
            };
            let tiles = Tiles {
                folder: scanned,
                thumbnails: &thumbnails,
                marks: &marks,
                size,
                keyed_to,
            };
            ui.spacing_mut().item_spacing = Vec2::splat(TILE_GAP);
            let mut action = None;
            for row in shown.chunks(columns) {
                ui.horizontal(|ui| {
                    for &index in row {
                        if let Some(picked) = tile(ui, &tiles, index) {
                            action = Some(picked);
                        }
                    }
                });
            }
            action.or(keyed)
        });
        frame.inner
    });
    scroll.inner
}

/// What every tile of the grid needs.
struct Tiles<'a> {
    folder: &'a ScannedFolder,
    thumbnails: &'a EntryThumbnails<'a>,
    marks: &'a LibraryMarks<'a>,
    size: TileSize,
    /// The stack the arrow keys just moved to, scrolled into view.
    keyed_to: Option<usize>,
}

/// How many tiles of `size` fit across `width`, at least one.
fn columns_across(width: f32, size: TileSize) -> usize {
    let tile = stack_tile::width(size) + TILE_GAP;
    // Rounded down, as a tile that doesn't fit wraps to the next row.
    ((width + TILE_GAP) / tile).floor().max(1.0) as usize
}

/// What `key` asks for, with `shown_stack` shown, among the `shown` stacks laid out
/// `columns` to a row: an arrow selects the stack it moves to, or the first while none
/// of them is shown, and Return opens the shown one.
fn key_action(
    key: GridKey,
    shown: &[usize],
    shown_stack: Option<usize>,
    columns: usize,
) -> Option<LibraryAction> {
    let position = shown_stack.and_then(|stack| shown.iter().position(|&kept| kept == stack));
    let (Some(stack), Some(position)) = (shown_stack, position) else {
        let first = *shown.first()?;
        return (key != GridKey::Open)
            .then_some(LibraryAction::SelectStack(first, EntryClick::Only));
    };
    if key == GridKey::Open {
        return Some(LibraryAction::OpenStack(stack));
    }
    let to = key.step(position, shown.len(), columns);
    let moved_to = *shown.get(to)?;
    (to != position).then_some(LibraryAction::SelectStack(moved_to, EntryClick::Only))
}

/// The tile of the stack at `index`. Returns the action the user picked on it, by
/// click, double-click or context menu.
fn tile(ui: &mut egui::Ui, tiles: &Tiles<'_>, index: usize) -> Option<LibraryAction> {
    let Tiles {
        folder,
        thumbnails,
        marks,
        ..
    } = tiles;
    let title = stack_row::title_of(folder, index, marks.names);
    let row = StackRow::of(folder, index, &title, thumbnails, marks)?;
    let selection = library_groups::stack_selection(marks, index);
    let response = stack_tile::show(ui, &row, selection, tiles.size);
    if tiles.keyed_to == Some(index) {
        response.scroll_to_me(None);
    }
    let exported = folder.key(index).and_then(|key| marks.exported.get(key));
    let result = marks.results.get(index);
    let menu = stack_row::context_menu(&response, index, &title, result, exported, marks);
    let clicked = if response.double_clicked() {
        Some(LibraryAction::OpenStack(index))
    } else if response.clicked() {
        let click = library_groups::entry_click(ui.input(|input| input.modifiers));
        Some(LibraryAction::SelectStack(index, click))
    } else {
        None
    };
    menu.or(clicked)
}
