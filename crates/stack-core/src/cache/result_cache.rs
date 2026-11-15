//! The cache folder: storing finished stacks and reading them back.

use std::fs;
use std::fs::File;
use std::io;
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::cache_error::CacheError;
use super::cache_key::CacheKey;
use super::cached_result::{self, CachedResult};
use super::result_header::ResultHeader;
use crate::stack::{StackOutput, StackSettings};

/// Extension of a cached result file.
const EXTENSION: &str = "fsresult";

/// Extension of a result while it is written. It is renamed once complete, so a crash
/// or a full disk never leaves a truncated file under a real key.
const PARTIAL_EXTENSION: &str = "partial";

/// A folder of finished stacks, one file per [`CacheKey`].
///
/// A 20 MP result takes about 160 MB.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultCache {
    folder: PathBuf,
}

impl ResultCache {
    /// A cache in `folder`, which is created when the first result is stored.
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// The folder that holds the cached results.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Stores `output`, stacked with `settings`, under `key`, replacing any earlier result.
    ///
    /// # Errors
    ///
    /// Returns an error if the folder can't be created or the file can't be written.
    pub fn store(
        &self,
        key: CacheKey,
        output: &StackOutput,
        settings: &StackSettings,
    ) -> Result<(), CacheError> {
        let started = Instant::now();
        fs::create_dir_all(&self.folder).map_err(|source| CacheError::CreateFolder {
            path: self.folder.clone(),
            source,
        })?;
        let path = self.path_of(key);
        let partial = path.with_extension(PARTIAL_EXTENSION);
        let written =
            write_file(&partial, output, settings).and_then(|()| fs::rename(&partial, &path));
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
        Ok(())
    }

    /// Reads the result stored under `key`.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no such result, or its file is damaged or from an
    /// unknown version of the app.
    pub fn load(&self, key: CacheKey) -> Result<CachedResult, CacheError> {
        let started = Instant::now();
        let file = File::open(self.path_of(key)).map_err(CacheError::Read)?;
        let actual = file.metadata().map_err(CacheError::Read)?.len();
        let mut reader = BufReader::new(file);
        let header = ResultHeader::read_from(&mut reader)?;
        // Checked before reading, so a damaged header can't ask for a huge allocation.
        let expected = ResultHeader::LEN + header.data_len();
        if actual != expected {
            return Err(CacheError::WrongLength { expected, actual });
        }
        let result = cached_result::read_body(&mut reader, header).map_err(CacheError::Read)?;
        tracing::debug!("Read the cached result {key} in {:.0?}", started.elapsed());
        Ok(result)
    }

    fn path_of(&self, key: CacheKey) -> PathBuf {
        self.folder.join(format!("{key}.{EXTENSION}"))
    }
}

fn write_file(path: &Path, output: &StackOutput, settings: &StackSettings) -> io::Result<()> {
    let mut writer = BufWriter::new(File::create(path)?);
    cached_result::write_result(&mut writer, output, settings)?;
    writer.flush()
}
