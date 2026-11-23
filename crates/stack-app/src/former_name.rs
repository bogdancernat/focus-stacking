//! Moves what the app saved under its former name to its current one, so the first launch
//! after the rename to Focaccia keeps the library, the settings and the cached results.

use std::fs;
use std::path::PathBuf;

use crate::cache_folder;

/// The app's name before M12 renamed it Focaccia.
const FORMER_APP_NAME: &str = "Focus Stacker";

/// Moves eframe's storage and the cache folder to the current name, unless the current
/// name already has them. Runs before eframe opens its storage. A failed move is logged,
/// and the app then starts without what was saved under the former name.
pub fn move_saved_folders() {
    move_folder(
        eframe::storage_dir(FORMER_APP_NAME),
        eframe::storage_dir(stack_core::APP_NAME),
    );
    move_folder(
        Some(cache_folder::app_caches(FORMER_APP_NAME)),
        Some(cache_folder::app_caches(stack_core::APP_NAME)),
    );
}

/// Renames `from` to `to` when only `from` exists. Both sit in the same Library folder,
/// so the rename is a cheap move on one volume.
fn move_folder(from: Option<PathBuf>, to: Option<PathBuf>) {
    let (Some(from), Some(to)) = (from, to) else {
        return;
    };
    if to.exists() || !from.exists() {
        return;
    }
    match fs::rename(&from, &to) {
        Ok(()) => tracing::info!("Moved {} to {}", from.display(), to.display()),
        Err(error) => tracing::warn!(
            "Could not move {} to {}: {error}",
            from.display(),
            to.display()
        ),
    }
}
