//! Asking where to save several exported TIFFs at once.

use std::fs;
use std::path::{Path, PathBuf};

/// Name of the folder, inside the opened one, that the TIFFs are saved in by default.
const DEFAULT_OUTPUT_FOLDER: &str = "Stacked";

/// Asks where to save the TIFFs, starting in `<folder>/Stacked`, which is created
/// for the purpose. Returns `None` if the user cancels.
pub fn pick(folder: &Path) -> Option<PathBuf> {
    let default = folder.join(DEFAULT_OUTPUT_FOLDER);
    // On a read-only card it can't be created; the dialog then starts in `folder`.
    let created = !default.exists() && fs::create_dir(&default).is_ok();
    let start = if default.is_dir() { &default } else { folder };
    // The native dialog is modal, so blocking this frame until it closes is fine.
    let picked = rfd::FileDialog::new()
        .set_title("Save the Stacked TIFFs In")
        .set_directory(start)
        .pick_folder();
    if created && picked.as_deref() != Some(default.as_path()) {
        // Best effort: it only goes if still empty, so nothing of the user's is lost.
        let _ = fs::remove_dir(&default);
    }
    picked
}
