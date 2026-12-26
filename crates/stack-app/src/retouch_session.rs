//! Retouching one result: the frame to copy from, and what picking it needs.

mod picking;

use eframe::egui;
use egui::Pos2;
use stack_core::{
    Brush, CacheKey, ChangedArea, ImageSize, Orientation, ResultCache, RetouchCanvas,
    RetouchedTiles, StrokePoint, StrokeSource,
};

use crate::background_job::BackgroundJob;
use crate::brush_settings::{BrushSettings, BrushTool};
use crate::loaded_result::LoadedResult;
use crate::result_display::ResultDisplay;
use crate::retouch_overlays::RetouchOverlays;
use crate::retouch_source::{RetouchSource, SourceFrames};
use crate::retouch_view::{HistoryStep, Peek, RetouchView, StepState};

/// A result being retouched.
pub struct RetouchSession {
    /// The key of the result in the cache.
    pub key: CacheKey,
    /// Index of the stack in the folder open when retouching started.
    pub stack: usize,
    pub display: ResultDisplay,
    /// Whether any retouch was made or undone.
    pub changed: bool,
    pub peek: Peek,
    pub overlays: RetouchOverlays,
    frames: SourceFrames,
    /// The stacked frames, by index into the stack's frames.
    stacked_frames: Vec<usize>,
    source: RetouchSource,
    /// The result itself, once read back from the cache.
    loaded: Option<LoadedResult>,
    loading: Option<BackgroundJob<LoadedResult>>,
    /// Where on the image to pick the first source frame once it has loaded.
    start_at: Pos2,
}

impl RetouchSession {
    /// Starts retouching the result of the stack at `stack`, under `key` in `cache`,
    /// stacked from `frames`, which are the stack's frames at `stacked_frames`. First
    /// copies from the frame sharpest at `start_at`, in texture coordinates.
    pub fn start(
        (stack, key): (usize, CacheKey),
        display: ResultDisplay,
        frames: SourceFrames,
        stacked_frames: Vec<usize>,
        start_at: Pos2,
        cache: ResultCache,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<Self> {
        let loading = BackgroundJob::spawn("retouch load", egui_ctx, move |_| {
            LoadedResult::read(key, &cache)
        })?;
        Ok(Self {
            key,
            stack,
            display,
            changed: false,
            peek: Peek::default(),
            overlays: RetouchOverlays::default(),
            frames,
            stacked_frames,
            source: RetouchSource::default(),
            loaded: None,
            loading: Some(loading),
            start_at,
        })
    }

    /// What the viewer shows of it, with the brush at `settings`.
    pub fn view(&self, settings: BrushSettings) -> RetouchView<'_> {
        let canvas = self.loaded.as_ref().map(|loaded| &loaded.canvas);
        RetouchView {
            source_number: self.source_frame().map(|frame| frame + 1),
            source: self.source.texture(),
            peek: self.peek,
            settings,
            undo: step_state(canvas.is_some_and(RetouchCanvas::can_undo)),
            redo: step_state(canvas.is_some_and(RetouchCanvas::can_redo)),
            reset: step_state(canvas.is_some_and(|canvas| !canvas.retouched().is_empty())),
            // Out of the way of a stroke.
            areas: self.overlays.areas().filter(|_| !self.is_painting()),
            highlight: self.overlays.highlight,
            retouched: self
                .overlays
                .retouched()
                .filter(|_| settings.tool == BrushTool::Erase && self.peek == Peek::Result),
        }
    }

    /// The frame to copy from, by index into the stack's frames.
    pub fn source_frame(&self) -> Option<usize> {
        self.stacked_frames.get(self.source.picked()?).copied()
    }

    /// Picks up what loaded in the background, and makes what is drawn over the image
    /// with `tool`. Call once per frame.
    ///
    /// # Errors
    ///
    /// Returns why the result or the source frame couldn't be loaded.
    pub fn poll(&mut self, tool: BrushTool, egui_ctx: &egui::Context) -> anyhow::Result<()> {
        if let Some(loaded) = self.loading.as_mut().and_then(BackgroundJob::poll) {
            self.loading = None;
            self.loaded = Some(loaded?);
            self.pick_sharpest_at(self.start_at);
        }
        // A frame never changes under a stroke.
        if self.is_painting() {
            return Ok(());
        }
        if let Some(loaded) = &self.loaded {
            let picked = self.source.picked();
            let orientation = self.frames.orientation;
            self.overlays
                .follow(loaded, picked, tool, orientation, egui_ctx);
        }
        self.source.poll(&self.frames, egui_ctx)
    }

    /// Paints or erases with `brush` through `points`, in texture coordinates. Returns the areas that
    /// changed. Does nothing until what it needs has loaded.
    pub fn paint(&mut self, tool: BrushTool, brush: Brush, points: &[Pos2]) -> Vec<ChangedArea> {
        let points: Vec<StrokePoint> = points
            .iter()
            .map(|&point| self.stored_point(point))
            .collect();
        let Some(loaded) = &mut self.loaded else {
            return Vec::new();
        };
        let source = match (tool, self.source.image()) {
            (BrushTool::Paint, Some(frame)) => StrokeSource::Frame(frame),
            (BrushTool::Paint, None) => return Vec::new(),
            (BrushTool::Erase, _) => StrokeSource::Result,
        };
        for point in points {
            loaded.canvas.paint(brush, point, source);
        }
        loaded.canvas.take_changes()
    }

    /// Lifts the brush, ending the stroke being painted, if any. Returns whether that
    /// stroke changed anything.
    pub fn finish_stroke(&mut self) -> bool {
        let changed = self
            .loaded
            .as_mut()
            .is_some_and(|loaded| loaded.canvas.finish_stroke());
        if changed {
            self.overlays.forget_retouched();
        }
        changed
    }

    /// What is retouched so far, once the result has loaded.
    pub fn retouches(&self) -> Option<&RetouchedTiles> {
        Some(self.loaded.as_ref()?.canvas.retouched())
    }

    /// Undoes or redoes one stroke. Returns the areas that changed.
    pub fn step(&mut self, step: HistoryStep) -> Vec<ChangedArea> {
        let Some(loaded) = &mut self.loaded else {
            return Vec::new();
        };
        match step {
            HistoryStep::Undo => loaded.canvas.undo(),
            HistoryStep::Redo => loaded.canvas.redo(),
        }
        self.overlays.forget_retouched();
        loaded.canvas.take_changes()
    }

    /// Brings the whole stacked result back. Returns the areas that changed.
    pub fn reset(&mut self) -> Vec<ChangedArea> {
        let Some(loaded) = &mut self.loaded else {
            return Vec::new();
        };
        loaded.canvas.reset();
        self.overlays.forget_retouched();
        loaded.canvas.take_changes()
    }

    /// The result's size as stored, and how it is turned to show upright.
    pub fn layout(&self) -> (ImageSize, Orientation) {
        (self.frames.size, self.frames.orientation)
    }

    /// Whether a stroke is being painted.
    pub fn is_painting(&self) -> bool {
        self.loaded
            .as_ref()
            .is_some_and(|loaded| loaded.canvas.is_painting())
    }

    /// Where `point`, in texture coordinates of the upright image, lies in the stored one.
    fn stored_point(&self, point: Pos2) -> StrokePoint {
        let (stored, orientation) = self.layout();
        let upright = orientation.upright_size(stored);
        let (x, y) = orientation.stored_point(
            point.x * upright.width as f32,
            point.y * upright.height as f32,
            stored,
        );
        StrokePoint { x, y }
    }
}

fn step_state(available: bool) -> StepState {
    if available {
        StepState::Available
    } else {
        StepState::Nothing
    }
}
