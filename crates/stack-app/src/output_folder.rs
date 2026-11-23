//! Asking where to save exported TIFFs, for one TIFF or several, starting in the
//! opened folder's `Stacked` folder or in a folder the user chose.

use std::fs;
use std::path::{Path, PathBuf};

/// Name of the folder, inside the opened one, that the TIFFs are saved in by default.
const DEFAULT_OUTPUT_FOLDER: &str = "Stacked";

/// Where a save dialog starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogStart<'a> {
    /// In the `Stacked` folder inside this folder, made for the dialog if needed.
    StackedIn(&'a Path),
    /// In this folder, e.g. one the user chose for every export.
    Folder(&'a Path),
}

/// Asks for a file to save one TIFF in, starting at `start` with `file_name` filled
/// in. Returns `None` if the user cancels.
pub fn pick_file(start: DialogStart<'_>, file_name: &str) -> Option<PathBuf> {
    let default = DefaultFolder::prepare(start);
    // The native dialog is modal, so blocking this frame until it closes is fine.
    let picked = rfd::FileDialog::new()
        .set_title("Export 16-bit TIFF")
        .set_file_name(file_name)
        .set_directory(default.start())
        .add_filter("16-bit TIFF", &["tif", "tiff"])
        .save_file();
    default.finish(picked.as_deref().and_then(Path::parent));
    picked
}

/// Asks for a folder to save several TIFFs in, starting at `start`. Returns `None` if
/// the user cancels.
pub fn pick_folder(start: DialogStart<'_>) -> Option<PathBuf> {
    let default = DefaultFolder::prepare(start);
    // The native dialog is modal, so blocking this frame until it closes is fine.
    let picked = rfd::FileDialog::new()
        .set_title("Save the Stacked TIFFs In")
        .set_directory(default.start())
        .pick_folder();
    default.finish(picked.as_deref());
    picked
}

/// The folder a save dialog starts in, made for the dialog if it is a `Stacked`
/// folder that isn't there yet.
struct DefaultFolder {
    path: PathBuf,
    /// Where the dialog starts: `path`, or the opened folder if a `Stacked` folder
    /// can't be made, e.g. on a read-only card.
    start: PathBuf,
    /// Whether `path` was made for the dialog, so it goes again if left unused.
    origin: Origin,
}

/// Whether the `Stacked` folder was there before the dialog, or made for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    Existing,
    MadeForDialog,
}

impl DefaultFolder {
    /// Makes the `Stacked` folder `start` names unless it is there already.
    fn prepare(start: DialogStart<'_>) -> Self {
        let folder = match start {
            DialogStart::StackedIn(folder) => folder,
            DialogStart::Folder(folder) => {
                return Self {
                    path: folder.to_owned(),
                    start: folder.to_owned(),
                    origin: Origin::Existing,
                };
            }
        };
        let path = folder.join(DEFAULT_OUTPUT_FOLDER);
        let origin = if !path.exists() && fs::create_dir(&path).is_ok() {
            Origin::MadeForDialog
        } else {
            Origin::Existing
        };
        let start = if path.is_dir() { &path } else { folder }.to_owned();
        Self {
            path,
            start,
            origin,
        }
    }

    fn start(&self) -> &Path {
        &self.start
    }

    /// Removes the folder again if it was made for the dialog and the TIFFs go
    /// elsewhere: `used` is the folder they go in, or `None` if the user cancelled.
    fn finish(self, used: Option<&Path>) {
        if self.origin == Origin::MadeForDialog && used != Some(self.path.as_path()) {
            // Best effort: it only goes if still empty, so nothing of the user's is lost.
            let _ = fs::remove_dir(&self.path);
        }
    }
}
