//! The cache folder: storing finished stacks and reading them back.

use std::fs;
use std::fs::File;
use std::io;
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

use super::cache_error::CacheError;
use super::cache_key::CacheKey;
use super::cached_result::{self, CachedResult};
use super::eviction;
use super::result_header::ResultHeader;
use super::{result_placements, result_retouches, result_thumbnail};
use crate::byte_size::ByteSize;
use crate::stack::{StackOutput, StackSettings};

/// Extension of a cached result file.
pub(super) const EXTENSION: &str = "fsresult";

/// Extension of a result while it is written. It is renamed once complete, so a crash
/// or a full disk never leaves a truncated file under a real key.
pub(super) const PARTIAL_EXTENSION: &str = "partial";

/// A folder of finished stacks, one file per [`CacheKey`], kept under a size limit.
///
/// A 20 MP result takes about 160 MB. Past the limit, the least recently stored or
/// read results are deleted first, except retouched ones: stacking again can't bring
/// those back. Each result can have small files beside it that go with it: a thumbnail,
/// how its frames line up with it, and its retouches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultCache {
    folder: PathBuf,
    max_size: ByteSize,
}

impl ResultCache {
    /// A cache in `folder`, created when the first result is stored, that keeps its
    /// results within `max_size` in all.
    pub fn new(folder: PathBuf, max_size: ByteSize) -> Self {
        Self { folder, max_size }
    }

    /// The folder that holds the cached results.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Stores `output` under `key`, with its frame placements, replacing any earlier
    /// result and its retouches. It was stacked from `stacked_frames`, by index into the
    /// stack's frames, with `settings`. Then deletes the least recently used results that
    /// no longer fit.
    ///
    /// # Errors
    ///
    /// Returns an error if the folder can't be created or the file can't be written,
    /// or if `stacked_frames` doesn't list one frame per frame of the depth map.
    pub fn store(
        &self,
        key: CacheKey,
        output: &StackOutput,
        settings: &StackSettings,
        stacked_frames: &[usize],
    ) -> Result<(), CacheError> {
        let started = Instant::now();
        fs::create_dir_all(&self.folder).map_err(|source| CacheError::CreateFolder {
            path: self.folder.clone(),
            source,
        })?;
        let path = self.path_of(key);
        // First, so what belongs to an earlier result never ends up beside this one.
        result_placements::remove_beside(&path).map_err(CacheError::Remove)?;
        result_retouches::remove_beside(&path).map_err(CacheError::Remove)?;
        let partial = path.with_extension(PARTIAL_EXTENSION);
        let written = write_file(&partial, output, settings, stacked_frames)
            .and_then(|()| fs::rename(&partial, &path));
        if let Err(error) = written {
            // Best effort: the partial file is useless, and a leftover only wastes space.
            let _ = fs::remove_file(&partial);
            return Err(CacheError::Write(error));
        }
        tracing::info!(
            "Cached the result as {} in {:.0?}",
            path.display(),
            started.elapsed()
        );
        // The result is complete without its placements, so failing to keep them only
        // means that it can't be retouched.
        if let Some(placements) = &output.placements {
            match result_placements::write_beside(&path, placements) {
                Ok(()) => tracing::info!(
                    "Kept how its {} frames line up with it",
                    placements.frame_count()
                ),
                Err(error) => tracing::warn!("Cannot keep the frame placements: {error}"),
            }
        }
        // The result is safe on disk, so a failed clean-up only costs disk space.
        if let Err(error) = eviction::trim(&self.folder, self.max_size) {
            tracing::warn!("Cannot trim the result cache: {error}");
        }
        Ok(())
    }

    /// The header of the result stored under `key`, or `None` if there is none.
    /// A result from an older version of the app is deleted and counts as none, so it
    /// doesn't take up space until the cache fills up.
    ///
    /// Cheap: only the header is read, not the pixels.
    ///
    /// # Errors
    ///
    /// Returns an error if the file can't be read or is damaged.
    pub fn header(&self, key: CacheKey) -> Result<Option<ResultHeader>, CacheError> {
        let file = match File::open(self.path_of(key)) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(CacheError::Read(error)),
        };
        match read_header(file) {
            Ok((header, _)) => Ok(Some(header)),
            Err(CacheError::UnknownFormat) => {
                tracing::info!(
                    "Deleting the cached result {key}: it is damaged or from an older version"
                );
                self.remove(key)?;
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    /// Reads the result stored under `key`, and marks it as recently used.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no such result, or its file is damaged or from an
    /// unknown version of the app.
    pub fn load(&self, key: CacheKey) -> Result<CachedResult, CacheError> {
        let started = Instant::now();
        let file = File::open(self.path_of(key)).map_err(CacheError::Read)?;
        // The modification time stands for the last use, which decides what is
        // deleted first. Failing to update it only makes the result look older.
        if let Err(error) = file.set_modified(SystemTime::now()) {
            tracing::debug!("Cannot mark the cached result {key} as used: {error}");
        }
        let (header, mut reader) = read_header(file)?;
        let result = cached_result::read_body(&mut reader, &header).map_err(CacheError::Read)?;
        tracing::debug!("Read the cached result {key} in {:.0?}", started.elapsed());
        Ok(result)
    }

    /// Deletes the result stored under `key`, and the small files beside it. Does
    /// nothing if there is none.
    ///
    /// # Errors
    ///
    /// Returns an error if a file exists but can't be deleted.
    pub fn remove(&self, key: CacheKey) -> Result<(), CacheError> {
        let path = self.path_of(key);
        // They go first, so a failure never leaves them without their result.
        result_thumbnail::remove_beside(&path).map_err(CacheError::Remove)?;
        result_placements::remove_beside(&path).map_err(CacheError::Remove)?;
        result_retouches::remove_beside(&path).map_err(CacheError::Remove)?;
        match fs::remove_file(&path) {
            Ok(()) => {
                tracing::info!("Removed the cached result {key}");
                Ok(())
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(CacheError::Remove(error)),
        }
    }

    pub(super) fn path_of(&self, key: CacheKey) -> PathBuf {
        self.folder.join(format!("{key}.{EXTENSION}"))
    }
}

fn write_file(
    path: &Path,
    output: &StackOutput,
    settings: &StackSettings,
    stacked_frames: &[usize],
) -> io::Result<()> {
    let mut writer = BufWriter::new(File::create(path)?);
    cached_result::write_result(&mut writer, output, settings, stacked_frames)?;
    writer.flush()
}

/// Reads the header of `file` and checks the file's length against it, leaving the
/// reader at the pixel data.
fn read_header(file: File) -> Result<(ResultHeader, BufReader<File>), CacheError> {
    let actual = file.metadata().map_err(CacheError::Read)?.len();
    let mut reader = BufReader::new(file);
    let (header, header_len) = ResultHeader::read_from(&mut reader)?;
    // Checked before reading on, so a damaged header can't ask for a huge allocation.
    let expected = header_len + header.data_len();
    if actual != expected {
        return Err(CacheError::WrongLength { expected, actual });
    }
    Ok((header, reader))
}
