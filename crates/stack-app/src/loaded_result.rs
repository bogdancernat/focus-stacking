//! A result read back from the cache to be retouched.

use anyhow::Context as _;
use stack_core::{CacheKey, DepthMap, ResultCache, RetouchCanvas};

/// What retouching needs of a result.
pub struct LoadedResult {
    pub canvas: RetouchCanvas,
    /// Which frame is sharpest where.
    pub depth: DepthMap,
}

impl LoadedResult {
    /// Reads the result under `key` from `cache`, with its earlier retouches. Slow: call
    /// it off the UI thread.
    pub fn read(key: CacheKey, cache: &ResultCache) -> anyhow::Result<Self> {
        let result = cache
            .load(key)
            .context("cannot load the result to retouch")?;
        let retouches = cache
            .retouches(key, result.image.size())
            .context("cannot load the earlier retouches")?;
        Ok(Self {
            canvas: RetouchCanvas::new(result.image, retouches),
            depth: result.depth,
        })
    }
}
