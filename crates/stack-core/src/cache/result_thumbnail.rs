//! Small PNG thumbnails beside the cached results, so a result can be shown without
//! reading it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use image::{ExtendedColorType, ImageFormat};

use super::cache_error::CacheError;
use super::cache_key::CacheKey;
use super::result_cache::{PARTIAL_EXTENSION, ResultCache};
use crate::raster::PreviewImage;

/// Extension of a result's thumbnail, which shares the result file's name.
const THUMBNAIL_EXTENSION: &str = "png";

impl ResultCache {
    /// Stores `thumbnail` as the thumbnail of the result under `key`, replacing any
    /// earlier one. Thumbnails are small, so they don't count towards the size limit,
    /// but they are deleted with their results.
    ///
    /// # Errors
    ///
    /// Returns an error if the file can't be written, e.g. because the cache folder
    /// doesn't exist yet.
    pub fn store_thumbnail(
        &self,
        key: CacheKey,
        thumbnail: &PreviewImage,
    ) -> Result<(), CacheError> {
        let path = thumbnail_beside(&self.path_of(key));
        // Written under another name and renamed once complete, like a result, so a
        // crash never leaves a truncated thumbnail.
        let partial = path.with_extension(format!("{THUMBNAIL_EXTENSION}.{PARTIAL_EXTENSION}"));
        let size = thumbnail.size();
        let written = image::save_buffer_with_format(
            &partial,
            thumbnail.pixels(),
            size.width,
            size.height,
            ExtendedColorType::Rgba8,
            ImageFormat::Png,
        )
        .map_err(CacheError::WriteThumbnail)
        .and_then(|()| fs::rename(&partial, &path).map_err(CacheError::Write));
        if written.is_err() {
            // Best effort: the partial file is useless, and a leftover only wastes space.
            let _ = fs::remove_file(&partial);
        }
        written?;
        tracing::debug!("Cached the thumbnail of {key} as {}", path.display());
        Ok(())
    }

    /// The thumbnail of the result under `key`, or `None` if it has none.
    ///
    /// # Errors
    ///
    /// Returns an error if the file can't be read or is damaged.
    pub fn thumbnail(&self, key: CacheKey) -> Result<Option<PreviewImage>, CacheError> {
        let png = match fs::read(thumbnail_beside(&self.path_of(key))) {
            Ok(png) => png,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(CacheError::Read(error)),
        };
        let decoded = image::load_from_memory_with_format(&png, ImageFormat::Png)
            .map_err(CacheError::DamagedThumbnail)?;
        Ok(Some(PreviewImage::from_decoded(decoded)))
    }
}

/// Deletes the thumbnail of the result file at `result`. Does nothing if it has none.
pub(super) fn remove_beside(result: &Path) -> io::Result<()> {
    match fs::remove_file(thumbnail_beside(result)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

/// Where the thumbnail of the result file at `result` is kept.
fn thumbnail_beside(result: &Path) -> PathBuf {
    result.with_extension(THUMBNAIL_EXTENSION)
}
