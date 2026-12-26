//! Retouching one result: the frame to copy from, and what picking it needs.

use anyhow::Context as _;
use eframe::egui;
use egui::Pos2;
use stack_core::{CacheKey, DepthMap, ResultCache};

use crate::background_job::BackgroundJob;
use crate::retouch_source::{RetouchSource, SourceFrames};
use crate::viewer_texture::ViewerTexture;

/// Whether the viewer shows the retouched result or the frame to copy from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Peek {
    #[default]
    Result,
    /// The source frame in place of the result, while its key is held.
    Source,
}

/// A result being retouched.
pub struct RetouchSession {
    /// The key of the result in the cache.
    pub key: CacheKey,
    pub peek: Peek,
    frames: SourceFrames,
    /// The stacked frames, by index into the stack's frames.
    stacked_frames: Vec<usize>,
    source: RetouchSource,
    /// Which frame is sharpest where, once read back from the cache.
    depth: Option<DepthMap>,
    loading: Option<BackgroundJob<DepthMap>>,
    /// Where on the image to pick the first source frame once `depth` is there.
    start_at: Pos2,
}

/// What the viewer shows of a retouching session.
#[derive(Clone, Copy)]
pub struct RetouchView<'a> {
    /// The number of the frame to copy from, counted from 1 as in the filmstrip.
    pub source_number: Option<usize>,
    /// The frame to copy from, once it has loaded.
    pub source: Option<&'a ViewerTexture>,
    pub peek: Peek,
}

impl RetouchSession {
    /// Starts retouching the result under `key` in `cache`, stacked from `frames`,
    /// which are the stack's frames at `stacked_frames`. First copies from the frame
    /// sharpest at `start_at`, in texture coordinates.
    pub fn start(
        key: CacheKey,
        frames: SourceFrames,
        stacked_frames: Vec<usize>,
        start_at: Pos2,
        cache: ResultCache,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<Self> {
        let loading = BackgroundJob::spawn("retouch load", egui_ctx, move |_| {
            let result = cache
                .load(key)
                .context("cannot load the result to retouch")?;
            Ok(result.depth)
        })?;
        Ok(Self {
            key,
            peek: Peek::default(),
            frames,
            stacked_frames,
            source: RetouchSource::default(),
            depth: None,
            loading: Some(loading),
            start_at,
        })
    }

    /// What the viewer shows of it.
    pub fn view(&self) -> RetouchView<'_> {
        RetouchView {
            source_number: self.source_frame().map(|frame| frame + 1),
            source: self.source.texture(),
            peek: self.peek,
        }
    }

    /// The frame to copy from, by index into the stack's frames.
    pub fn source_frame(&self) -> Option<usize> {
        self.stacked_frames.get(self.source.picked()?).copied()
    }

    /// Picks up what loaded in the background. Call once per frame.
    ///
    /// # Errors
    ///
    /// Returns why the result or the source frame couldn't be loaded.
    pub fn poll(&mut self, egui_ctx: &egui::Context) -> anyhow::Result<()> {
        if let Some(depth) = self.loading.as_mut().and_then(BackgroundJob::poll) {
            self.loading = None;
            self.depth = Some(depth?);
            self.pick_sharpest_at(self.start_at);
        }
        self.source.poll(&self.frames, egui_ctx)
    }

    /// Copies from the frame sharpest at `point`, in texture coordinates. Does nothing
    /// outside the image.
    pub fn pick_sharpest_at(&mut self, point: Pos2) {
        let Some(depth) = &self.depth else {
            return;
        };
        let stored = depth.size();
        let upright = self.frames.orientation.upright_size(stored);
        let (x, y) = self.frames.orientation.stored_point(
            point.x * upright.width as f32,
            point.y * upright.height as f32,
            stored,
        );
        if let Some(index) = depth.sharpest_at(x, y) {
            self.source.pick(index);
        }
    }

    /// Copies from the frame at `frame` of the stack or, if that wasn't stacked, from
    /// the next one that was, going the same way from the current one.
    pub fn pick_frame(&mut self, frame: usize) {
        let forward = self.source_frame().is_none_or(|current| frame >= current);
        let found = if forward {
            self.stacked_frames.iter().position(|&index| index >= frame)
        } else {
            self.stacked_frames
                .iter()
                .rposition(|&index| index <= frame)
        };
        if let Some(index) = found {
            self.source.pick(index);
        }
    }
}
