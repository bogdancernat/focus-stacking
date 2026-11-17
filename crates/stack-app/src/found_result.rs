//! Finding the stacks of a folder that already have a result in the cache.

use std::time::Instant;

use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
use stack_core::{CacheKey, FocusStack, ResultCache, ResultHeader};

use crate::display_text::error_message;
use crate::stack_result::{StackResult, StoredResult};

/// A stack whose result is already in the cache, e.g. from an earlier session.
pub struct FoundResult {
    /// Index of the stack in the folder.
    pub stack: usize,
    /// The key its result is cached under.
    pub key: CacheKey,
    /// The result's size and settings.
    pub header: ResultHeader,
}

impl From<FoundResult> for StackResult {
    fn from(found: FoundResult) -> Self {
        Self {
            stack: found.stack,
            size: found.header.size,
            settings: found.header.settings,
            stacked_frames: found.header.stacked_frames,
            stored: StoredResult::Cached(found.key),
        }
    }
}

/// The key each of `stacks` is cached under, worked out in parallel. `None` for a
/// stack whose files can't be read, which is logged.
///
/// Touches every frame's file details, so call it off the UI thread.
pub fn stack_keys(stacks: &[FocusStack]) -> Vec<Option<CacheKey>> {
    stacks
        .par_iter()
        .enumerate()
        .map(|(stack, frames)| match CacheKey::of_stack(frames) {
            Ok(key) => Some(key),
            Err(error) => {
                let message = error_message(&error);
                tracing::warn!("Stack {}: cannot read its files: {message}", stack + 1);
                None
            }
        })
        .collect()
}

/// Looks up the stacks with `keys` in `cache`, in parallel. A stack whose lookup
/// fails is logged and treated as not stacked.
pub fn find_cached_results(keys: &[Option<CacheKey>], cache: &ResultCache) -> Vec<FoundResult> {
    let started = Instant::now();
    let found: Vec<FoundResult> = keys
        .par_iter()
        .enumerate()
        .filter_map(|(stack, key)| {
            let key = (*key)?;
            match cache.header(key) {
                Ok(header) => header.map(|header| FoundResult { stack, key, header }),
                Err(error) => {
                    let message = error_message(&error);
                    tracing::warn!("Stack {}: cannot look up its result: {message}", stack + 1);
                    None
                }
            }
        })
        .collect();
    tracing::info!(
        "Found cached results for {} of {} stacks in {:.0?}",
        found.len(),
        keys.len(),
        started.elapsed()
    );
    found
}
