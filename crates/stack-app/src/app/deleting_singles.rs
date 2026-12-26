//! Moving single images to the Trash once the user confirms, one or all selected.

use std::path::PathBuf;

use anyhow::Context as _;
use eframe::egui;
use egui::{Key, Modifiers};

use super::StackerApp;
use crate::confirmation::Confirmation;
use crate::display_text::display_name;
use crate::selected_entries::SelectedEntries;
use crate::trash_files;
use crate::view_mode::ViewerLayout;

/// Most file names the confirmation dialog lists, so it stays a readable size.
const MAX_LISTED_NAMES: usize = 5;

impl StackerApp {
    /// Deletes the selected single images on <kbd>Delete</kbd>, once the user confirms.
    /// Does nothing while a stack is shown.
    pub(super) fn delete_singles_on_key(&mut self, ui: &egui::Ui) {
        // While a stack is being renamed, Delete edits its name. The grid shows no image.
        if ui.ctx().text_edit_focused() || self.layout == ViewerLayout::Grid {
            return;
        }
        let Some(folder) = &self.folder else {
            return;
        };
        if folder.shown_single().is_none() {
            return;
        }
        // egui calls a Mac's Delete key Backspace, and Fn+Delete Delete.
        let pressed = ui.input_mut(|input| {
            input.consume_key(Modifiers::NONE, Key::Backspace)
                || input.consume_key(Modifiers::NONE, Key::Delete)
        });
        if pressed {
            let selected = folder.selected_singles.clone();
            self.delete_singles(&selected, ui.ctx());
        }
    }

    /// Asks the user to confirm, then moves the single images at `indices` to the Trash
    /// and removes them from the library.
    pub(super) fn delete_singles(&mut self, indices: &SelectedEntries, egui_ctx: &egui::Context) {
        let Some(folder) = &self.folder else {
            return;
        };
        let paths: Vec<PathBuf> = indices
            .iter()
            .filter_map(|index| folder.single_path(index))
            .collect();
        let (what, description) = match paths.as_slice() {
            [] => return,
            [path] => (
                display_name(path).into_owned(),
                "You can put it back from the Trash in Finder.".to_owned(),
            ),
            _ => (format!("{} images", paths.len()), several_images(&paths)),
        };
        let title = format!("Move {what} to the Trash?");
        if trash_files::confirm_trash(&title, &description, &paths) == Confirmation::Cancelled {
            return;
        }
        let trashed = trash_files::move_to_trash(&paths)
            .with_context(|| format!("moving {what} to the Trash"));
        if let Err(error) = trashed {
            // Any that did move leave the library when the folder is scanned again.
            self.show_error(&error);
            return;
        }
        if let Some(folder) = &mut self.folder {
            folder.remove_singles(indices, egui_ctx);
        }
        self.show_notice(format!("Moved {what} to the Trash"));
    }
}

/// What the confirmation dialog says about the images at `paths`: the first few names.
fn several_images(paths: &[PathBuf]) -> String {
    let names: Vec<_> = paths
        .iter()
        .take(MAX_LISTED_NAMES)
        .map(|path| display_name(path))
        .collect();
    let names = names.join(", ");
    let listed = match paths.len().saturating_sub(MAX_LISTED_NAMES) {
        0 => names,
        more => format!("{names} and {more} more"),
    };
    format!("{listed} will be moved to the Trash. You can put them back from the Trash in Finder.")
}
