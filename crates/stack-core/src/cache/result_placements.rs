//! How a result's frames line up with it, in a small file beside the cached result.
//!
//! Kept apart from the result, so results stored before this existed stay readable:
//! they just have no placements.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::cache_error::CacheError;
use super::cache_key::CacheKey;
use super::placements_format;
use super::result_cache::{PARTIAL_EXTENSION, ResultCache};
use crate::stack::FramePlacements;

/// Extension of a result's placements, which share the result file's name.
const PLACEMENTS_EXTENSION: &str = "placements";

impl ResultCache {
    /// How the frames of the result under `key` line up with it, or `None` if that
    /// wasn't kept, as for results from older versions of the app.
    ///
    /// # Errors
    ///
    /// Returns an error if the file can't be read or is damaged.
    pub fn placements(&self, key: CacheKey) -> Result<Option<FramePlacements>, CacheError> {
        match fs::read(placements_beside(&self.path_of(key))) {
            Ok(bytes) => placements_format::decode(&bytes)
                .map(Some)
                .ok_or(CacheError::DamagedPlacements),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(CacheError::Read(error)),
        }
    }
}

/// Writes `placements` beside the result file at `result`.
pub(super) fn write_beside(result: &Path, placements: &FramePlacements) -> io::Result<()> {
    let path = placements_beside(result);
    // Written under another name and renamed once complete, like a result.
    let partial = path.with_extension(format!("{PLACEMENTS_EXTENSION}.{PARTIAL_EXTENSION}"));
    let written = fs::write(&partial, placements_format::encode(placements))
        .and_then(|()| fs::rename(&partial, &path));
    if written.is_err() {
        // Best effort: the partial file is useless, and a leftover only wastes space.
        let _ = fs::remove_file(&partial);
    }
    written
}

/// Deletes the placements of the result file at `result`. Does nothing if it has none.
pub(super) fn remove_beside(result: &Path) -> io::Result<()> {
    match fs::remove_file(placements_beside(result)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

/// Where the placements of the result file at `result` are kept.
fn placements_beside(result: &Path) -> PathBuf {
    result.with_extension(PLACEMENTS_EXTENSION)
}
