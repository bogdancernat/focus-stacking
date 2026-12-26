//! Finished stacks: where each result is kept, and the one the viewer shows.

use std::mem;
use std::sync::Arc;

use anyhow::Context as _;
use eframe::egui;
use stack_core::{
    CacheKey, DepthMap, ImageSize, LinearImage, ResultCache, StackOutput, StackSettings,
};

use crate::result_display::ResultDisplay;
use crate::retouch_session::RetouchView;
use crate::selection::index_after_removal;
use crate::shown_result::{ResultLoad, ResultPreviews, ShownResult};
use crate::texture_with_thumbnail::TextureWithThumbnail;

/// A stack that finished.
pub struct StackResult {
    /// Index of the stack in the opened folder.
    pub stack: usize,
    /// Width and height of the result.
    pub size: ImageSize,
    /// The settings it was stacked with.
    pub settings: StackSettings,
    /// The frames it was stacked from, by index into the stack's frames, in shot order.
    /// The depth map's frame indices count through this list.
    pub stacked_frames: Vec<usize>,
    /// Where the full-size result is kept.
    pub stored: StoredResult,
}

/// Where a finished stack's full-size result is kept.
#[derive(Clone)]
pub enum StoredResult {
    /// In the result cache on disk, under this key.
    Cached(CacheKey),
    /// In memory, because it couldn't be cached. Shared, not copied, with the threads
    /// that read it: it takes hundreds of megabytes.
    InMemory(Arc<StackOutput>),
}

impl StoredResult {
    /// Runs `read` on the full-size image and depth map, loading them from `cache` if
    /// needed. Slow: call it off the UI thread.
    pub fn read<T>(
        &self,
        cache: &ResultCache,
        read: impl FnOnce(&LinearImage, &DepthMap) -> T,
    ) -> anyhow::Result<T> {
        match self {
            Self::Cached(key) => {
                let cached = cache
                    .load(*key)
                    .context("cannot load the result from the cache")?;
                Ok(read(&cached.image, &cached.depth))
            }
            Self::InMemory(output) => Ok(read(&output.image, &output.depth)),
        }
    }
}

/// The finished stacks of the opened folder, at most one result per stack.
///
/// Only the selected stack's result is uploaded for display; the others wait in the
/// cache, so memory stays flat however many stacks are stacked.
#[derive(Default)]
pub struct StackResults {
    results: Vec<StackResult>,
    /// The selected stack's result, uploaded for the viewer.
    shown: Option<ShownResult>,
    /// The selected stack's result, being loaded to become `shown`.
    loading: Option<ResultLoad>,
}

impl StackResults {
    /// The result of the stack at index `stack`, if it has one.
    pub fn get(&self, stack: usize) -> Option<&StackResult> {
        self.results.iter().find(|result| result.stack == stack)
    }

    /// The uploaded result of the stack at index `stack`, if it is ready to show.
    pub fn shown(&self, stack: usize) -> Option<&ShownResult> {
        self.shown.as_ref().filter(|shown| shown.stack == stack)
    }

    /// Keeps `result`, in place of any earlier result of the same stack.
    pub fn insert(&mut self, result: StackResult) {
        let stack = result.stack;
        self.results.retain(|kept| kept.stack != stack);
        self.results.push(result);
        // Whatever shows or loads for this stack is now out of date.
        self.shown.take_if(|shown| shown.stack == stack);
        self.loading.take_if(|load| load.stack == stack);
        tracing::debug!("{} stacks have a result", self.results.len());
    }

    /// Shows `previews` as the result of the stack at index `stack`.
    pub fn show(&mut self, stack: usize, previews: ResultPreviews, egui_ctx: &egui::Context) {
        self.shown = Some(ShownResult::upload(stack, previews, egui_ctx));
        self.loading = None;
    }

    /// Makes the shown result follow the `selected` stack: drops any other stack's,
    /// and loads the selected stack's result if it has one, shown as `display` says.
    /// Call once per frame.
    ///
    /// A result that can't be loaded, e.g. because its cache file was deleted, is
    /// forgotten and the error returned.
    pub fn follow_selection(
        &mut self,
        selected: Option<usize>,
        display: &ResultDisplay,
        cache: &ResultCache,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<()> {
        let Some(stack) = selected.filter(|&stack| self.get(stack).is_some()) else {
            self.shown = None;
            self.loading = None;
            return Ok(());
        };
        if self.shown(stack).is_some() {
            return Ok(());
        }
        // Another stack's textures would only take memory.
        self.shown = None;
        if self
            .loading
            .as_ref()
            .is_some_and(|load| load.stack == stack)
        {
            return self.poll_load(egui_ctx);
        }
        let Some(stored) = self.get(stack).map(|result| result.stored.clone()) else {
            return Ok(());
        };
        // A clone for the loading thread: an orientation and one path.
        let display = display.clone();
        match ResultLoad::start(stack, stored, display, cache.clone(), egui_ctx) {
            Ok(load) => self.loading = Some(load),
            Err(error) => return Err(self.forget(stack, error)),
        }
        Ok(())
    }

    /// Takes out the result of the stack at index `stack`, if it has one, and stops
    /// showing or loading it.
    pub fn remove(&mut self, stack: usize) -> Option<StackResult> {
        let position = self
            .results
            .iter()
            .position(|result| result.stack == stack)?;
        self.shown.take_if(|shown| shown.stack == stack);
        self.loading.take_if(|load| load.stack == stack);
        Some(self.results.swap_remove(position))
    }

    /// Drops the result of the stack at `removed`, and moves the indices of the
    /// stacks after it up by one.
    pub fn remove_stack(&mut self, removed: usize) {
        let kept = mem::take(&mut self.results)
            .into_iter()
            .filter_map(|mut result| {
                result.stack = index_after_removal(result.stack, removed)?;
                Some(result)
            });
        self.results = kept.collect();
        // Their indices are stale. The selection's result reloads on the next frame.
        self.shown = None;
        self.loading = None;
    }

    fn poll_load(&mut self, egui_ctx: &egui::Context) -> anyhow::Result<()> {
        let Some(load) = &mut self.loading else {
            return Ok(());
        };
        let Some(outcome) = load.poll() else {
            return Ok(());
        };
        let stack = load.stack;
        self.loading = None;
        match outcome {
            Ok(previews) => {
                self.shown = Some(ShownResult::upload(stack, previews, egui_ctx));
                Ok(())
            }
            Err(error) => Err(self.forget(stack, error)),
        }
    }

    /// Forgets the result of `stack`, which failed with `error`, so it isn't retried
    /// on every frame. Returns the error, explained.
    fn forget(&mut self, stack: usize, error: anyhow::Error) -> anyhow::Error {
        self.results.retain(|result| result.stack != stack);
        error.context(format!("cannot show the result of Stack {}", stack + 1))
    }
}

/// What the viewer's Result mode can show for the selected stack.
#[derive(Clone, Copy)]
pub enum ResultView<'a> {
    /// The stack is running: its latest live result, once one has arrived.
    Live(Option<&'a TextureWithThumbnail>),
    /// The stack finished, and its result is being loaded from the cache.
    Loading,
    /// The stack finished: its image and its depth map.
    Final {
        image: &'a TextureWithThumbnail,
        depth: &'a TextureWithThumbnail,
        /// Set while the result is being retouched.
        retouch: Option<RetouchView<'a>>,
    },
}
