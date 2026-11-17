//! Stacking one stack of the opened folder on a background thread.

use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use eframe::egui;
use stack_core::{
    Cancelled, GpuContext, JobContext, PreviewImage, Progress, ResultCache, StackError,
    StackSettings, Stage,
};

use crate::background_job::BackgroundJob;
use crate::export;
use crate::frame_contributions;
use crate::frame_preview::max_texture_edge;
use crate::shown_result::ResultPreviews;
use crate::stack_request::StackRequest;
use crate::stacked::Stacked;
use crate::texture_with_thumbnail::{PreviewWithThumbnail, TextureWithThumbnail};

/// How a stack run ended.
pub enum RunOutcome {
    /// The stack was stacked, in this long. Boxed, since its previews make it far
    /// larger than the other outcomes.
    Finished {
        stacked: Box<Stacked>,
        took: Duration,
    },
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
    live_results: Receiver<PreviewWithThumbnail>,
    /// The latest live result, uploaded for the viewer.
    live_texture: Option<TextureWithThumbnail>,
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
        let orientation = request.frames.orientation();
        let job = BackgroundJob::spawn("stacking", egui_ctx, move |job: &JobContext| {
            let send_live_result = |preview: PreviewImage| {
                // A send error means the run was dropped, so nobody needs the preview.
                let _ = sender.send(PreviewWithThumbnail::new(preview.upright(orientation)));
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
            let previews = ResultPreviews::of(&output.image, &output.depth, max_edge, orientation);
            frame_contributions::log(request.stack, &request.stacked_frames, &previews.shares);
            job.report(Progress::new(Stage::Saving, 0, 1));
            let exported = request
                .export
                .as_ref()
                .map(|to| export::save_in_folder(&output.image, &included, to));
            let mut stacked = Stacked::keep(output, previews, request, &settings, &cache);
            stacked.exported = exported;
            Ok(stacked)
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
            let texture = TextureWithThumbnail::upload(egui_ctx, "live result", &preview);
            self.live_texture = Some(texture);
        }
        let result = self.job.poll()?;
        let outcome = match result {
            Ok(stacked) => RunOutcome::Finished {
                stacked: Box::new(stacked),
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
    pub fn live_result(&self) -> Option<&TextureWithThumbnail> {
        self.live_texture.as_ref()
    }

    /// The latest progress report, if one has arrived.
    pub fn progress(&self) -> Option<Progress> {
        self.job.progress()
    }
}
