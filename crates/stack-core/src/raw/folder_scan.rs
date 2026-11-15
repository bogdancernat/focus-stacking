//! Finds the RAW files in a folder.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// File extension of Olympus / OM System RAW files, compared case-insensitively.
const ORF_EXTENSION: &str = "orf";

/// Error returned when a folder cannot be listed.
#[derive(Debug, thiserror::Error)]
pub enum FolderScanError {
    /// The folder, or one of its entries, could not be read.
    #[error("cannot read folder {path}")]
    ReadFolder {
        /// The folder being listed.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: io::Error,
    },
}

/// Lists the `.ORF` files directly inside `folder`, sorted by file name.
///
/// Subfolders are not searched. Hidden files are skipped.
///
/// # Errors
///
/// Returns [`FolderScanError::ReadFolder`] if the folder or one of its entries
/// cannot be read.
pub fn find_raw_files(folder: &Path) -> Result<Vec<PathBuf>, FolderScanError> {
    let read_error = |source| FolderScanError::ReadFolder {
        path: folder.to_owned(),
        source,
    };

    let mut raw_files = Vec::new();
    for entry in fs::read_dir(folder).map_err(read_error)? {
        let entry = entry.map_err(read_error)?;
        let path = entry.path();
        if path.is_file() && is_raw_file_name(&path) {
            raw_files.push(path);
        }
    }

    // Camera file names count up per shot, so name order is shot order.
    raw_files.sort();
    Ok(raw_files)
}

/// Whether `path` names a visible `.ORF` file.
fn is_raw_file_name(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(OsStr::to_str) else {
        return false;
    };
    // macOS writes `._NAME.ORF` metadata files next to the real ones on
    // exFAT memory cards. They are not images.
    if name.starts_with('.') {
        return false;
    }
    path.extension()
        .and_then(OsStr::to_str)
        .is_some_and(|extension| extension.eq_ignore_ascii_case(ORF_EXTENSION))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_orf_in_any_case_and_rejects_hidden_and_other_files() {
        assert!(is_raw_file_name(Path::new("P1010001.ORF")));
        assert!(is_raw_file_name(Path::new("dir/p1010001.orf")));
        assert!(!is_raw_file_name(Path::new("._P1010001.ORF")));
        assert!(!is_raw_file_name(Path::new("P1010001.JPG")));
        assert!(!is_raw_file_name(Path::new("ORF")));
    }
}
