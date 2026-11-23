//! Adding folders to the library, by dialog or by dropping them on the window,
//! showing them, and taking them out.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::anyhow;
use eframe::egui;

use super::StackerApp;
use crate::display_text::{display_name, display_path};
use crate::library_folders::Presence;

impl StackerApp {
    /// Asks for folders, adds them to the library, and shows the first.
    pub(super) fn pick_and_add_folders(&mut self, egui_ctx: &egui::Context) {
        let mut dialog = rfd::FileDialog::new().set_title("Add Folders to the Library");
        if let Some(folder) = &self.folder {
            dialog = dialog.set_directory(&folder.path);
        }
        // The native dialog is modal, so blocking this frame until it closes is fine.
        let Some(paths) = dialog.pick_folders() else {
            return;
        };
        self.add_folders(paths, egui_ctx);
    }

    /// Adds folders dropped onto the window to the library, and shows the first.
    /// A dropped file adds the folder it is in.
    pub(super) fn add_dropped_folders(&mut self, ui: &egui::Ui) {
        let dropped: Vec<PathBuf> = ui.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .map(|file| file.path().to_owned())
                .collect()
        });
        let folders = dropped.into_iter().filter_map(|path| {
            if path.is_dir() {
                Some(path)
            } else {
                path.parent().map(Path::to_owned)
            }
        });
        let folders: Vec<PathBuf> = folders.collect();
        if !folders.is_empty() {
            self.add_folders(folders, ui.ctx());
        }
    }

    /// Adds `folders` to the library, and shows the first.
    fn add_folders(&mut self, folders: Vec<PathBuf>, egui_ctx: &egui::Context) {
        // The same folder reached through a symlink or `..` is added once.
        let folders: Vec<PathBuf> = folders
            .into_iter()
            .map(|path| fs::canonicalize(&path).unwrap_or(path))
            .collect();
        for folder in &folders {
            tracing::info!("Adding {} to the library", folder.display());
            self.library_folders.add(folder.clone());
        }
        if let Some(first) = folders.first() {
            self.show_library_folder(first, egui_ctx);
        }
    }

    /// Shows the library folder at `path`, unless it is shown already. A folder that
    /// can't be found is marked so, and stays in the library.
    pub(super) fn show_library_folder(&mut self, path: &Path, egui_ctx: &egui::Context) {
        if self
            .folder
            .as_ref()
            .is_some_and(|folder| folder.path == path)
        {
            return;
        }
        if !path.is_dir() {
            self.library_folders.mark(path, Presence::Missing);
            let error = anyhow!(
                "cannot find {}: is its card or drive connected?",
                display_path(path)
            );
            self.show_error(&error);
            return;
        }
        self.library_folders.mark(path, Presence::Found);
        self.open_folder(path.to_owned(), egui_ctx);
    }

    /// Takes the folder at `path` out of the library, closing it if it is shown. Its
    /// files stay where they are.
    pub(super) fn remove_library_folder(&mut self, path: &Path) {
        self.library_folders.remove(path);
        self.folder_summaries.remove(path);
        if self
            .folder
            .as_ref()
            .is_some_and(|folder| folder.path == path)
        {
            self.close_folder();
        }
        tracing::info!("Removed {} from the library", path.display());
        self.show_notice(format!(
            "Removed {} from the library. Its files stay where they are.",
            display_name(path)
        ));
    }
}
