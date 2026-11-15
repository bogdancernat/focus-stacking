//! Stacking one stack of the opened folder on a background thread.

use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use eframe::egui;
use egui::TextureHandle;
use stack_core::{
    Cancelled, FocusStack, GpuContext, JobContext, PreviewImage, Progress, StackError, StackOutput,
    StackSettings,
};

use crate::background_job::BackgroundJob;
use crate::export::default_file_name;
use crate::frame_preview::max_texture_edge;
use crate::thumbnails;

/// What a finished run hands back.
pub struct Stacked {
    /// The full-size result.
    pub output: StackOutput,
    /// The result in sRGB, shrunk to fit a texture if needed, made on the job's thread.
    pub preview: PreviewImage,
    /// The depth map in gray levels, nearest white, shrunk like `preview`.
    pub depth_preview: PreviewImage,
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
    /// The file name an export of the result suggests.
    pub file_name: String,
    job: BackgroundJob<Stacked>,
    /// Downscaled copies of the blend so far, sent by the job while it stacks.
    live_results: Receiver<PreviewImage>,
    /// The latest live result, uploaded for the viewer.
    live_texture: Option<TextureHandle>,
    started: Instant,
    /// The user asked to stop, and the job hasn't stopped yet.
    cancelling: bool,
}

impl StackRun {
    /// Starts stacking `frames`, the folder's stack number `stack`, with `settings`.
    pub fn start(
        gpu: GpuContext,
        stack: usize,
        frames: FocusStack,
        settings: StackSettings,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<Self> {
        tracing::info!("Stacking {} frames with {settings:?}", frames.frames.len());
        let file_name = default_file_name(&frames);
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
            match stack_core::stack_frames_on_gpu(&gpu, &frames, &settings, job, live) {
                Ok(output) => {
                    let preview = PreviewImage::from_linear(&output.image).into_thumbnail(max_edge);
                    let depth_preview = output.depth.to_preview().into_thumbnail(max_edge);
                    Ok(Stacked {
                        output,
                        preview,
                        depth_preview,
                    })
                }
                // Kept as the bare `Cancelled`, so a stop can be told apart from a failure.
                Err(StackError::Cancelled(cancelled)) => Err(cancelled.into()),
                Err(error) => Err(error.into()),
            }
        })?;
        Ok(Self {
            stack,
            file_name,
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
            self.live_texture = Some(thumbnails::upload(egui_ctx, "live result", &preview));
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
    pub fn live_result(&self) -> Option<&TextureHandle> {
        self.live_texture.as_ref()
    }

    /// The latest progress report, if one has arrived.
    pub fn progress(&self) -> Option<Progress> {
        self.job.progress()
    }
}
