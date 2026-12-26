//! The RAW files of a folder as they are on disk at one moment, to tell when they change.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::Context as _;

/// What tells one version of a file from another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FileStamp {
    size: u64,
    /// `None` on a file system that keeps no modification times.
    modified: Option<SystemTime>,
}

/// The RAW files directly inside a folder, with their sizes and modification times.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FolderSnapshot(BTreeMap<PathBuf, FileStamp>);

impl FolderSnapshot {
    /// Lists the RAW files in `folder` as they are now. Reads no file contents.
    pub fn take(folder: &Path) -> anyhow::Result<Self> {
        let raw_files = stack_core::find_raw_files(folder).context("listing RAW files")?;
        let stamped = raw_files.into_iter().filter_map(|path| {
            // A file deleted since the listing isn't in the folder any more.
            let metadata = fs::metadata(&path).ok()?;
            let stamp = FileStamp {
                size: metadata.len(),
                modified: metadata.modified().ok(),
            };
            Some((path, stamp))
        });
        Ok(Self(stamped.collect()))
    }

    /// The files, sorted by name.
    pub fn paths(&self) -> impl Iterator<Item = &Path> {
        self.0.keys().map(PathBuf::as_path)
    }

    /// The files that are gone from `newer`, or have other contents there.
    pub fn outdated_in(&self, newer: &Self) -> Vec<PathBuf> {
        self.0
            .iter()
            .filter(|&(path, stamp)| newer.0.get(path) != Some(stamp))
            .map(|(path, _)| path.clone())
            .collect()
    }
}
