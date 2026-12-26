//! Deleting the least recently used results when the cache grows past its size limit.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::result_cache::{EXTENSION, PARTIAL_EXTENSION};
use super::{result_placements, result_retouches, result_thumbnail};
use crate::byte_size::ByteSize;

/// Deletes the least recently used results in `folder`, with the small files beside
/// them, until the rest fit in `max_size`, and any leftover of an interrupted write.
/// Retouched results are kept and don't count: they hold work that stacking again can't
/// bring back.
///
/// Call it right after storing a result: results are stored one at a time, so any
/// partial file then is from a write that crashed.
pub(super) fn trim(folder: &Path, max_size: ByteSize) -> io::Result<()> {
    let mut entries = Vec::new();
    for item in fs::read_dir(folder)? {
        let item = item?;
        let path = item.path();
        match path.extension().and_then(OsStr::to_str) {
            Some(EXTENSION) if result_retouches::exists_beside(&path) => {}
            Some(EXTENSION) => {
                let metadata = item.metadata()?;
                let len = metadata.len();
                let last_used = metadata.modified()?;
                entries.push(CacheEntry {
                    path,
                    len,
                    last_used,
                });
            }
            Some(PARTIAL_EXTENSION) => fs::remove_file(&path)?,
            _ => {}
        }
    }
    let evicted = entries_to_evict(entries, max_size.0);
    for entry in &evicted {
        result_thumbnail::remove_beside(&entry.path)?;
        result_placements::remove_beside(&entry.path)?;
        fs::remove_file(&entry.path)?;
    }
    if !evicted.is_empty() {
        let freed = ByteSize(evicted.iter().map(|entry| entry.len).sum());
        tracing::info!(
            "Deleted the {} least recently used results ({freed}) to stay under {max_size}",
            evicted.len()
        );
    }
    Ok(())
}

/// One cached result file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CacheEntry {
    pub path: PathBuf,
    /// Length of the file, in bytes.
    pub len: u64,
    /// When the result was last stored or read: the file's modification time.
    pub last_used: SystemTime,
}

/// The entries to delete, least recently used first, so the rest fit in `max_len`
/// bytes. The most recently used entry is always kept, even if it alone is too big.
pub(super) fn entries_to_evict(mut entries: Vec<CacheEntry>, max_len: u64) -> Vec<CacheEntry> {
    entries.sort_by_key(|entry| entry.last_used);
    let mut total: u64 = entries.iter().map(|entry| entry.len).sum();
    // The newest is never a candidate: it is usually the result just stored.
    entries.pop();
    let mut evicted = Vec::new();
    for entry in entries {
        if total <= max_len {
            break;
        }
        total = total.saturating_sub(entry.len);
        evicted.push(entry);
    }
    evicted
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::*;

    fn entry(name: &str, len: u64, used_at_seconds: u64) -> CacheEntry {
        CacheEntry {
            path: PathBuf::from(name),
            len,
            last_used: UNIX_EPOCH + Duration::from_secs(used_at_seconds),
        }
    }

    fn names(entries: &[CacheEntry]) -> Vec<&str> {
        entries
            .iter()
            .filter_map(|entry| entry.path.to_str())
            .collect()
    }

    #[test]
    fn evicts_the_least_recently_used_until_the_rest_fit() {
        let entries = vec![entry("b", 4, 20), entry("a", 4, 10), entry("c", 4, 30)];
        assert_eq!(names(&entries_to_evict(entries, 8)), ["a"]);
    }

    #[test]
    fn evicts_nothing_while_under_the_limit() {
        let entries = vec![entry("a", 4, 10), entry("b", 4, 20)];
        assert!(entries_to_evict(entries, 8).is_empty());
    }

    #[test]
    fn keeps_the_newest_even_when_it_alone_is_too_big() {
        let entries = vec![entry("new", 20, 20), entry("old", 4, 10)];
        assert_eq!(names(&entries_to_evict(entries, 8)), ["old"]);
    }
}
