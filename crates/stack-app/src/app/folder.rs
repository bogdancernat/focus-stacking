//! Opening and closing the shown folder, and acting on the library's clicks.

use std::mem;
use std::path::PathBuf;

use eframe::egui;

use super::StackerApp;
use crate::opened_folder::OpenedFolder;
use crate::selected_entries::EntryClick;
use crate::stack_result::{StackResult, StackResults};
use crate::ui::library::{Library, LibraryAction};
use crate::ui::viewport::Viewport;
use crate::view_mode::ViewerLayout;

impl StackerApp {
    /// Picks up the folder's scan, thumbnails and preview, changes to its files, and the
    /// results a scan found in the cache.
    pub(super) fn poll_folder(&mut self, egui_ctx: &egui::Context) {
        let mut shown_before = self.selected_stack();
        let Some(folder) = &mut self.folder else {
            return;
        };
        if let Err(error) = folder.poll(egui_ctx) {
            self.folder = None;
            self.show_error(&error);
            return;
        }
        if let Some(moves) = folder.poll_changes(egui_ctx) {
            // The same stack at another index is still the one that was shown.
            shown_before = shown_before.and_then(|stack| moves.new_index(stack));
            self.follow_moves(&moves, egui_ctx);
        }
        if let Some(scanned) = self.folder.as_mut().and_then(OpenedFolder::scanned_mut) {
            for found in mem::take(&mut scanned.found_results) {
                self.results.insert(StackResult::from(found));
            }
        }
        // A finished scan shows the first stack, which may have a result in the cache.
        self.start_view_if_stack_changed(shown_before);
        self.record_folder_summary();
    }

    /// What the library panel shows.
    pub(super) fn library(&self) -> Library<'_> {
        Library {
            folders: &self.library_folders,
            summaries: &self.folder_summaries,
            folder: self.folder.as_ref(),
            results: &self.results,
            badges: self.result_badges(),
            stacking: self.stack_run.as_ref().map(|run| run.stack),
            names: &self.stack_names,
            exported: &self.exported_files,
            pile_offer: self.pile_offer(),
        }
    }

    pub(super) fn handle_library_action(
        &mut self,
        action: LibraryAction,
        egui_ctx: &egui::Context,
    ) {
        let shown_before = self.selected_stack();
        let folder = self.folder.as_mut();
        match (action, folder) {
            (LibraryAction::AddFolder, _) => self.pick_and_add_folders(egui_ctx),
            (LibraryAction::ShowFolder(path), _) => self.show_library_folder(&path, egui_ctx),
            (LibraryAction::RemoveFolder(path), _) => self.remove_library_folder(&path),
            (LibraryAction::DeleteStacks(indices), _) => self.delete_stacks(&indices, egui_ctx),
            (LibraryAction::DeleteSingles(indices), _) => self.delete_singles(&indices, egui_ctx),
            (LibraryAction::RenameStack(index, name), _) => self.rename_stack(index, &name),
            (LibraryAction::RemoveResult(index), _) => self.remove_result(index),
            (LibraryAction::ShowInFinder(index), _) => self.show_export_in_finder(index),
            (LibraryAction::SelectStack(index, click), Some(folder)) => {
                folder.click_stack(index, click, egui_ctx);
                self.start_view_if_stack_changed(shown_before);
            }
            (LibraryAction::OpenStack(index), Some(folder)) => {
                folder.click_stack(index, EntryClick::Only, egui_ctx);
                self.layout = ViewerLayout::Image;
                self.start_view_if_stack_changed(shown_before);
            }
            (LibraryAction::SelectSingle(index, click), Some(folder)) => {
                folder.click_single(index, click, egui_ctx);
            }
            // The grid shows only stacks, so there it always means those.
            (LibraryAction::SelectAll, Some(folder))
                if self.layout == ViewerLayout::Image && folder.shown_single().is_some() =>
            {
                folder.select_all_singles();
            }
            (LibraryAction::SelectAll | LibraryAction::SelectAllStacks, Some(_)) => {
                self.select_all_shown_stacks(egui_ctx);
                self.start_view_if_stack_changed(shown_before);
            }
            (LibraryAction::FilterStacks(filter), Some(folder)) => {
                tracing::debug!("Showing {} stacks", filter.label());
                folder.stack_filter = filter;
            }
            // No folder is open, so there is nothing to select.
            (_, None) => {}
        }
    }

    /// Selects every stack the library shows through its filter.
    fn select_all_shown_stacks(&mut self, egui_ctx: &egui::Context) {
        let badges = self.result_badges();
        let Some(folder) = &mut self.folder else {
            return;
        };
        let shown = folder.stack_filter.kept(&badges);
        folder.select_stacks(&shown, egui_ctx);
    }

    /// Opens `path` in place of the current folder.
    pub(super) fn open_folder(&mut self, path: PathBuf, egui_ctx: &egui::Context) {
        match OpenedFolder::open(path, self.cache.clone(), egui_ctx) {
            Ok(folder) => self.replace_folder(Some(folder)),
            Err(error) => self.show_error(&error),
        }
    }

    /// Closes the shown folder, e.g. once it is taken out of the library.
    pub(super) fn close_folder(&mut self) {
        self.replace_folder(None);
    }

    /// Shows `folder`, or nothing, in place of the current folder, and forgets what
    /// belonged to the old one.
    fn replace_folder(&mut self, folder: Option<OpenedFolder>) {
        // Dropping the old folder drops its scan job and its stack run, which cancels
        // them, and ends any Stack All.
        self.folder = folder;
        self.stack_run = None;
        self.queue = None;
        self.results = StackResults::default();
        self.viewport = Viewport::Fit;
        self.last_error = None;
        self.notice = None;
    }
}
