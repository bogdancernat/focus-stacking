//! What was retouched on a result, in a file beside the cached result.
//!
//! The result's own file never changes, so a retouch can always be erased again. The
//! file holds the retouched pixels, so showing or exporting them needs no RAW files.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::cache_error::CacheError;
use super::cache_key::CacheKey;
use super::cached_result::CachedResult;
use super::result_cache::{PARTIAL_EXTENSION, ResultCache};
use super::retouches_format;
use crate::raster::ImageSize;
use crate::retouch::RetouchedTiles;

/// Extension of a result's retouches, which share the result file's name.
const RETOUCHES_EXTENSION: &str = "retouches";

impl ResultCache {
    /// Stores `retouches` as those of the result under `key`, replacing any earlier ones.
    /// Without any retouched parts, deletes the earlier ones.
    ///
    /// # Errors
    ///
    /// Returns an error if the file can't be written or deleted.
    pub fn store_retouches(
        &self,
        key: CacheKey,
        retouches: &RetouchedTiles,
    ) -> Result<(), CacheError> {
        let result = self.path_of(key);
        if retouches.is_empty() {
            return remove_beside(&result).map_err(CacheError::Remove);
        }
        let path = retouches_beside(&result);
        // Written under another name and renamed once complete, so a crash never costs
        // the retouches made before.
        let partial = path.with_extension(format!("{RETOUCHES_EXTENSION}.{PARTIAL_EXTENSION}"));
        let written = fs::write(&partial, retouches_format::encode(retouches))
            .and_then(|()| fs::rename(&partial, &path));
        if written.is_err() {
            // Best effort: the partial file is useless, and a leftover only wastes space.
            let _ = fs::remove_file(&partial);
        }
        written.map_err(CacheError::Write)
    }

    /// The retouches of the result under `key`, which is `size` large, or `None` if it
    /// has none.
    ///
    /// # Errors
    ///
    /// Returns an error if the file can't be read, is damaged, or is for another size.
    pub fn retouches(
        &self,
        key: CacheKey,
        size: ImageSize,
    ) -> Result<Option<RetouchedTiles>, CacheError> {
        let bytes = match fs::read(retouches_beside(&self.path_of(key))) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(CacheError::Read(error)),
        };
        retouches_format::decode(&bytes)
            .filter(|retouches| retouches.size == size)
            .map(Some)
            .ok_or(CacheError::DamagedRetouches)
    }

    /// Whether the result under `key` is retouched. Cheap: only looks for the file.
    pub fn is_retouched(&self, key: CacheKey) -> bool {
        exists_beside(&self.path_of(key))
    }

    /// Reads the result stored under `key` as [`ResultCache::load`] does, with its
    /// retouches painted in.
    ///
    /// # Errors
    ///
    /// Returns an error if the result or its retouches can't be read.
    pub fn load_retouched(&self, key: CacheKey) -> Result<CachedResult, CacheError> {
        let mut result = self.load(key)?;
        if let Some(retouches) = self.retouches(key, result.image.size())? {
            retouches.apply_to(&mut result.image);
        }
        Ok(result)
    }
}

/// Whether the result file at `result` has retouches.
pub(super) fn exists_beside(result: &Path) -> bool {
    retouches_beside(result).exists()
}

/// Deletes the retouches of the result file at `result`. Does nothing if it has none.
pub(super) fn remove_beside(result: &Path) -> io::Result<()> {
    match fs::remove_file(retouches_beside(result)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

/// Where the retouches of the result file at `result` are kept.
fn retouches_beside(result: &Path) -> PathBuf {
    result.with_extension(RETOUCHES_EXTENSION)
}
