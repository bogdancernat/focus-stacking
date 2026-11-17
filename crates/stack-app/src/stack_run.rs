//! Stacking one stack of the opened folder on a background thread.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use eframe::egui;
use stack_core::{
    CacheKey, Cancelled, GpuContext, ImageSize, JobContext, PreviewImage, Progress, ResultCache,
    StackError, StackOutput, StackSettings, Stage,
};

use crate::background_job::BackgroundJob;
use crate::frame_contributions;
use crate::frame_preview::max_texture_edge;
use crate::shown_result::ResultPreviews;
use crate::stack_request::StackRequest;
use crate::stack_result::StoredResult;
use crate::viewer_texture::ViewerTexture;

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
}

/// How a stack run ended.
pub enum RunOutcome {
    /// The stack was stacked, in this long.
    Finished { stacked: Stacked, took: Duration },
    /// The user stopped it.
    Cancelled,
    /// It failed, for this reason.
    Failed(anyhow::Error),
}

/// A stack being stacked on the GPU, in the background.
///
/// Dropping it cancels the stacking.
pub struct StackRun {
    /// Index of the stack in the opened folder.
    pub stack: usize,
    job: BackgroundJob<Stacked>,
    /// Downscaled copies of the blend so far, sent by the job while it stacks.
    live_results: Receiver<PreviewImage>,
    /// The latest live result, uploaded for the viewer.
    live_texture: Option<ViewerTexture>,
    started: Instant,
    /// The user asked to stop, and the job hasn't stopped yet.
    cancelling: bool,
}

impl StackRun {
    /// Starts stacking the frames `request` asks for with `settings`, then saves the
    /// result to `cache`.
    pub fn start(
        gpu: GpuContext,
        request: StackRequest,
        settings: StackSettings,
        cache: ResultCache,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<Self> {
        tracing::info!(
            "Stacking {} of {} frames of Stack {} with {settings:?}",
            request.stacked_frames.len(),
            request.frames.frames.len(),
            request.stack + 1
        );
        let stack = request.stack;
        let (sender, live_results) = mpsc::channel();
        let repaint_ctx = egui_ctx.clone();
        let max_edge = max_texture_edge(egui_ctx);
        let job = BackgroundJob::spawn("stacking", egui_ctx, move |job: &JobContext| {
            let send_live_result = |preview| {
                // A send error means the run was dropped, so nobody needs the preview.
                let _ = sender.send(preview);
                repaint_ctx.request_repaint();
            };
            let live = Some(&send_live_result as &dyn Fn(PreviewImage));
            let included = request.included();
            let output =
                match stack_core::stack_frames_on_gpu(&gpu, &included, &settings, job, live) {
                    Ok(output) => output,
                    // Kept as the bare `Cancelled`, so a stop can be told apart from a failure.
                    Err(StackError::Cancelled(cancelled)) => return Err(cancelled.into()),
                    Err(error) => return Err(error.into()),
                };
            let previews = ResultPreviews::of(&output.image, &output.depth, max_edge);
            frame_contributions::log(request.stack, &request.stacked_frames, &previews.shares);
            job.report(Progress::new(Stage::Saving, 0, 1));
            Ok(Stacked::keep(output, previews, request, &settings, &cache))
        })?;
        Ok(Self {
            stack,
            job,
            live_results,
            live_texture: None,
            started: Instant::now(),
            cancelling: false,
        })
    }

    /// Picks up progress and the latest live result, and returns how the run ended
    /// once it has. Call once per frame.
    pub fn poll(&mut self, egui_ctx: &egui::Context) -> Option<RunOutcome> {
        // Only the newest live result is worth uploading.
        if let Some(preview) = self.live_results.try_iter().last() {
            self.live_texture = Some(ViewerTexture::upload(egui_ctx, "live result", &preview));
        }
        let result = self.job.poll()?;
        let outcome = match result {
            Ok(stacked) => RunOutcome::Finished {
                stacked,
                took: self.started.elapsed(),
            },
            Err(error) if error.is::<Cancelled>() => RunOutcome::Cancelled,
            Err(error) => RunOutcome::Failed(error.context("cannot stack")),
        };
        Some(outcome)
    }

    /// Asks the stacking to stop after the frame it is working on.
    pub fn cancel(&mut self) {
        self.job.cancel();
        self.cancelling = true;
    }

    /// Whether the user asked to stop and the run is still winding down.
    pub fn is_cancelling(&self) -> bool {
        self.cancelling
    }

    /// The latest live result, once one has arrived.
    pub fn live_result(&self) -> Option<&ViewerTexture> {
        self.live_texture.as_ref()
    }

    /// The latest progress report, if one has arrived.
    pub fn progress(&self) -> Option<Progress> {
        self.job.progress()
    }
}

impl Stacked {
    /// Saves `output`, the result of `request`, to `cache` and frees its memory, or
    /// keeps it in memory if it can't be cached.
    fn keep(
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
        }
    }
}
