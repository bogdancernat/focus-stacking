//! What the app remembers between runs: the open folder and the stacks' names.

use std::path::{Path, PathBuf};

use eframe::egui;

use super::StackerApp;
use crate::stack_names::StackNames;

/// Storage key of the folder that was open when the app last closed.
const LAST_FOLDER_KEY: &str = "last_folder";

/// Storage key of the names the user gave stacks.
const STACK_NAMES_KEY: &str = "stack_names";

impl StackerApp {
    /// Restores what an earlier run saved in `storage`: the stacks' names, then the
    /// folder that was open.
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
        let last_folder = storage.get_string(LAST_FOLDER_KEY);
        if let Some(path) = last_folder.and_then(|path| reopenable(Path::new(&path))) {
            self.open_folder(path, egui_ctx);
        }
    }

    /// Saves what [`Self::restore`] restores.
    pub(super) fn save_state(&self, storage: &mut dyn eframe::Storage) {
        storage.set_string(STACK_NAMES_KEY, self.stack_names.to_text());
        if let Some(folder) = &self.folder {
            // A path that isn't valid UTF-8 comes back altered and is then not reopened.
            storage.set_string(LAST_FOLDER_KEY, folder.path.to_string_lossy().into_owned());
        }
    }
}

/// The folder to show for `path`, as saved by an earlier session: `None` if it is
/// gone, e.g. on a card that was ejected.
fn reopenable(path: &Path) -> Option<PathBuf> {
    path.is_dir().then(|| path.to_owned())
}
