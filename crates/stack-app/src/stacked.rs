//! What a finished stack run hands back, and keeping its result in the cache.

use std::path::PathBuf;
use std::sync::Arc;

use stack_core::{CacheKey, ImageSize, ResultCache, StackOutput, StackSettings};

use crate::shown_result::ResultPreviews;
use crate::stack_request::StackRequest;
use crate::stack_result::StoredResult;

/// What a finished run hands back.
pub struct Stacked {
    /// The result and its depth map, shrunk for display on the job's thread.
    pub previews: ResultPreviews,
    /// Width and height of the full-size result.
    pub size: ImageSize,
    /// The settings it was stacked with.
    pub settings: StackSettings,
    /// The frames it was stacked from, by index into the stack's frames.
    pub stacked_frames: Vec<usize>,
    /// Where the full-size result is kept.
    pub stored: StoredResult,
    /// Why the result couldn't be cached, if it couldn't. It is then kept in memory.
    pub cache_error: Option<anyhow::Error>,
    /// Where the result was saved as a TIFF, or why it couldn't be, if the run was
    /// asked to save it.
    pub exported: Option<anyhow::Result<PathBuf>>,
}

impl Stacked {
    /// Saves `output`, the result of `request`, to `cache` and frees its memory, or
    /// keeps it in memory if it can't be cached.
    pub fn keep(
        output: StackOutput,
        previews: ResultPreviews,
        request: StackRequest,
        settings: &StackSettings,
        cache: &ResultCache,
    ) -> Self {
        let size = output.image.size();
        let StackRequest {
            frames,
            stacked_frames,
            ..
        } = request;
        let cached = CacheKey::of_stack(&frames).and_then(|key| {
            cache
                .store(key, &output, settings, &stacked_frames)
                .map(|()| key)
        });
        let (stored, cache_error) = match cached {
            Ok(key) => (StoredResult::Cached(key), None),
            Err(error) => {
                let error = anyhow::Error::new(error)
                    .context("cannot save the result to the cache, so it stays in memory");
                (StoredResult::InMemory(Arc::new(output)), Some(error))
            }
        };
        Self {
            previews,
            size,
            settings: *settings,
            stacked_frames,
            stored,
            cache_error,
            exported: None,
        }
    }
}
