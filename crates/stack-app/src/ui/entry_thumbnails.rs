//! The thumbnails the library draws on its entries: the frames' embedded previews,
//! and the stacked results.

use stack_core::{CacheKey, FocusStack};

use crate::result_thumbnails::ResultThumbnails;
use crate::thumbnails::{Thumbnail, Thumbnails};

/// The thumbnails of the shown folder's entries.
pub struct EntryThumbnails<'a> {
    /// The frames' thumbnails, by file.
    pub frames: &'a Thumbnails,
    /// The results' thumbnails, by the stacks' cache keys.
    pub results: &'a ResultThumbnails,
}

impl EntryThumbnails<'_> {
    /// The thumbnail of `stack`'s entry: its result's once loaded, else its first
    /// frame's. `key` is the stack's cache key, if known.
    pub fn of_stack(&self, stack: &FocusStack, key: Option<CacheKey>) -> Option<&Thumbnail> {
        let result = key.and_then(|key| self.results.get(key));
        result.or_else(|| {
            let first_frame = stack.frames.first()?;
            self.frames.get(&first_frame.path)
        })
    }
}
