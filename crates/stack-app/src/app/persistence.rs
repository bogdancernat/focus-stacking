//! What the app remembers between runs: the library's folders, the one shown, the
//! stacks' names and exported files, where Export saves, and the viewer's look. The appearance choice isn't here: eframe saves
//! it with egui's memory.

use std::path::PathBuf;

use eframe::egui;

use super::StackerApp;
use crate::exported_files::ExportedFiles;
use crate::folder_summaries::FolderSummaries;
use crate::library_folders::LibraryFolders;
use crate::output_settings::OutputSettings;
use crate::stack_names::StackNames;
use crate::tile_size::TileSize;
use crate::viewer_look::ViewerLook;

/// Storage key of the folder that was open when the app last closed.
const LAST_FOLDER_KEY: &str = "last_folder";

/// Storage key of the library's folders.
const LIBRARY_FOLDERS_KEY: &str = "library_folders";

/// Storage key of what each library folder held when last shown.
const FOLDER_SUMMARIES_KEY: &str = "folder_summaries";

/// Storage key of the names the user gave stacks.
const STACK_NAMES_KEY: &str = "stack_names";
/// Storage key of the file each stack was last exported to.
const EXPORTED_FILES_KEY: &str = "exported_files";
/// Storage key of where Export saves TIFFs.
const OUTPUT_SETTINGS_KEY: &str = "output_settings";
/// Storage key of how big the viewer's grid draws its tiles.
const TILE_SIZE_KEY: &str = "grid_tile_size";
/// Storage key of the viewer's look: the camera's, or as exported.
const VIEWER_LOOK_KEY: &str = "viewer_look";

impl StackerApp {
    /// Restores what an earlier run saved in `storage`: the stacks' names and the
    /// library, then the folder that was shown.
    pub(super) fn restore(
        &mut self,
        storage: Option<&dyn eframe::Storage>,
        egui_ctx: &egui::Context,
    ) {
        let Some(storage) = storage else {
            return;
        };
        if let Some(text) = storage.get_string(STACK_NAMES_KEY) {
            self.stack_names = StackNames::from_text(&text);
        }
        if let Some(text) = storage.get_string(EXPORTED_FILES_KEY) {
            self.exported_files = ExportedFiles::from_text(&text);
            tracing::info!("Restored {} exported files", self.exported_files.len());
        }
        if let Some(text) = storage.get_string(OUTPUT_SETTINGS_KEY) {
            self.output = OutputSettings::from_text(&text);
        }
        if let Some(text) = storage.get_string(VIEWER_LOOK_KEY) {
            self.look = ViewerLook::from_text(&text);
        }
        if let Some(text) = storage.get_string(TILE_SIZE_KEY) {
            self.tile_size = TileSize::from_text(&text);
        }
        if let Some(text) = storage.get_string(LIBRARY_FOLDERS_KEY) {
            self.library_folders = LibraryFolders::from_text(&text);
        }
        if let Some(text) = storage.get_string(FOLDER_SUMMARIES_KEY) {
            self.folder_summaries = FolderSummaries::from_text(&text);
        }
        // Empty when no folder was shown.
        let last_folder = storage
            .get_string(LAST_FOLDER_KEY)
            .filter(|path| !path.is_empty())
            .map(PathBuf::from);
        // Runs from before the library had only the folder that was open.
        if let Some(path) = &last_folder
            && self.library_folders.is_empty()
        {
            self.library_folders.add(path.clone());
        }
        self.library_folders.look_for_all();
        // A folder that is gone isn't shown; the library marks it as not found.
        let reopenable =
            last_folder.filter(|path| self.library_folders.contains(path) && path.is_dir());
        if let Some(path) = reopenable {
            self.open_folder(path, egui_ctx);
        }
    }

    /// Saves what [`Self::restore`] restores.
    pub(super) fn save_state(&self, storage: &mut dyn eframe::Storage) {
        storage.set_string(STACK_NAMES_KEY, self.stack_names.to_text());
        storage.set_string(EXPORTED_FILES_KEY, self.exported_files.to_text());
        storage.set_string(OUTPUT_SETTINGS_KEY, self.output.to_text());
        storage.set_string(LIBRARY_FOLDERS_KEY, self.library_folders.to_text());
        storage.set_string(FOLDER_SUMMARIES_KEY, self.folder_summaries.to_text());
        storage.set_string(VIEWER_LOOK_KEY, self.look.to_text().to_owned());
        storage.set_string(TILE_SIZE_KEY, self.tile_size.to_text());
        // A path that isn't valid UTF-8 comes back altered and is then not reopened.
        let shown = self
            .folder
            .as_ref()
            .map(|folder| folder.path.to_string_lossy());
        storage.set_string(LAST_FOLDER_KEY, shown.unwrap_or_default().into_owned());
    }
}
