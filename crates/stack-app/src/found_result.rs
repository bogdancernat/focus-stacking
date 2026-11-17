//! Finding the stacks of a folder that already have a result in the cache.

use std::time::Instant;

use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
use stack_core::{CacheError, CacheKey, FocusStack, ResultCache, ResultHeader};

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

/// Looks up each of `stacks` in `cache`, in parallel. A stack whose lookup fails is
/// logged and treated as not stacked.
///
/// Touches every frame's file details, so call it off the UI thread.
pub fn find_cached_results(stacks: &[FocusStack], cache: &ResultCache) -> Vec<FoundResult> {
    let started = Instant::now();
    let found: Vec<FoundResult> = stacks
        .par_iter()
        .enumerate()
        .filter_map(|(stack, frames)| match look_up(frames, cache) {
            Ok(found) => found.map(|(key, header)| FoundResult { stack, key, header }),
            Err(error) => {
                let message = error_message(&error);
                tracing::warn!("Stack {}: cannot look up its result: {message}", stack + 1);
                None
            }
        })
        .collect();
    tracing::info!(
        "Found cached results for {} of {} stacks in {:.0?}",
        found.len(),
        stacks.len(),
        started.elapsed()
    );
    found
}

fn look_up(
    frames: &FocusStack,
    cache: &ResultCache,
) -> Result<Option<(CacheKey, ResultHeader)>, CacheError> {
    let key = CacheKey::of_stack(frames)?;
    Ok(cache.header(key)?.map(|header| (key, header)))
}
