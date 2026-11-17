//! Opening a folder, and acting on the library's clicks.

use std::mem;
use std::path::PathBuf;

use eframe::egui;

use super::StackerApp;
use crate::opened_folder::{FolderContents, OpenedFolder};
use crate::stack_result::{StackResult, StackResults};
use crate::ui::library::{Library, LibraryAction};
use crate::ui::viewport::Viewport;

impl StackerApp {
    /// Picks up the folder's scan, thumbnails and preview, and the results the scan
    /// found in the cache.
    pub(super) fn poll_folder(&mut self, egui_ctx: &egui::Context) {
        let Some(folder) = &mut self.folder else {
            return;
        };
        if let Err(error) = folder.poll(egui_ctx) {
            self.folder = None;
            self.show_error(&error);
            return;
        }
        if let FolderContents::Scanned(scanned) = &mut folder.contents {
            for found in mem::take(&mut scanned.found_results) {
                self.results.insert(StackResult::from(found));
            }
        }
    }

    /// What the library panel shows.
    pub(super) fn library(&self) -> Library<'_> {
        Library {
            folder: self.folder.as_ref(),
            results: &self.results,
            stacking: self.stack_run.as_ref().map(|run| run.stack),
            names: &self.stack_names,
            batch: self.batch_button(),
        }
    }

    pub(super) fn handle_library_action(
        &mut self,
        action: LibraryAction,
        egui_ctx: &egui::Context,
    ) {
        let folder = self.folder.as_mut();
        match (action, folder) {
            (LibraryAction::OpenFolder, _) => self.pick_and_open_folder(egui_ctx),
            (LibraryAction::DeleteStack(index), _) => self.delete_stack(index, egui_ctx),
            (LibraryAction::DeleteSingle(index), _) => self.delete_single(index, egui_ctx),
            (LibraryAction::RenameStack(index, name), _) => self.rename_stack(index, &name),
            (LibraryAction::RemoveResult(index), _) => self.remove_result(index),
            (LibraryAction::StackAll, _) => self.start_batch(egui_ctx),
            (LibraryAction::SelectStack(index, click), Some(folder)) => {
                folder.click_stack(index, click, egui_ctx);
            }
            (LibraryAction::SelectSingle(index), Some(folder)) => {
                folder.select_single(index, egui_ctx);
            }
            // No folder is open, so there is nothing to select.
            (_, None) => {}
        }
    }

    fn pick_and_open_folder(&mut self, egui_ctx: &egui::Context) {
        let mut dialog = rfd::FileDialog::new().set_title("Open Folder");
        if let Some(folder) = &self.folder {
            dialog = dialog.set_directory(&folder.path);
        }

        // The native dialog is modal, so blocking this frame until it closes is fine.
        let Some(path) = dialog.pick_folder() else {
            return;
        };
        self.open_folder(path, egui_ctx);
    }

    /// Opens a folder dropped onto the window. A dropped file opens the folder it is in.
    pub(super) fn open_dropped_folder(&mut self, ui: &egui::Ui) {
        let dropped = ui.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_owned())
                .next()
        });
        let Some(path) = dropped else {
            return;
        };
        let folder = if path.is_dir() {
            path
        } else {
            let Some(parent) = path.parent() else {
                return;
            };
            parent.to_owned()
        };
        self.open_folder(folder, ui.ctx());
    }

    /// Opens `path` in place of the current folder.
    pub(super) fn open_folder(&mut self, path: PathBuf, egui_ctx: &egui::Context) {
        match OpenedFolder::open(path, self.cache.clone(), egui_ctx) {
            Ok(folder) => {
                // Replacing the old folder drops its scan job and its stack run,
                // which cancels them, and ends any Stack All.
                self.folder = Some(folder);
                self.stack_run = None;
                self.queue = None;
                self.results = StackResults::default();
                self.viewport = Viewport::Fit;
                self.last_error = None;
                self.notice = None;
            }
            Err(error) => self.show_error(&error),
        }
    }
}
