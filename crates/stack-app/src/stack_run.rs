//! Stacking one stack of the opened folder on a background thread.

use std::time::{Duration, Instant};

use eframe::egui;
use stack_core::{
    Cancelled, FocusStack, GpuContext, JobContext, Progress, StackError, StackOutput, StackSettings,
};

use crate::background_job::BackgroundJob;

/// How a stack run ended.
pub enum RunOutcome {
    /// The stack was stacked, in this long.
    Finished { output: StackOutput, took: Duration },
    /// The user stopped it.
    Cancelled,
    /// It failed, for this reason.
    Failed(anyhow::Error),
}

/// A stack being stacked on the GPU, in the background.
///
/// Dropping it cancels the stacking.
pub struct StackRun {
    job: BackgroundJob<StackOutput>,
    started: Instant,
    /// The user asked to stop, and the job hasn't stopped yet.
    cancelling: bool,
}

impl StackRun {
    /// Starts stacking `frames` with `settings`.
    pub fn start(
        gpu: GpuContext,
        frames: FocusStack,
        settings: StackSettings,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<Self> {
        tracing::info!("Stacking {} frames with {settings:?}", frames.frames.len());
        let job = BackgroundJob::spawn("stacking", egui_ctx, move |job: &JobContext| {
            match stack_core::stack_frames_on_gpu(&gpu, &frames, &settings, job) {
                Ok(output) => Ok(output),
                // Kept as the bare `Cancelled`, so a stop can be told apart from a failure.
                Err(StackError::Cancelled(cancelled)) => Err(cancelled.into()),
                Err(error) => Err(error.into()),
            }
        })?;
        Ok(Self {
            job,
            started: Instant::now(),
            cancelling: false,
        })
    }

    /// Picks up progress, and returns how the run ended once it has. Call once per frame.
    pub fn poll(&mut self) -> Option<RunOutcome> {
        let result = self.job.poll()?;
        let outcome = match result {
            Ok(output) => RunOutcome::Finished {
                output,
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

    /// The latest progress report, if one has arrived.
    pub fn progress(&self) -> Option<Progress> {
        self.job.progress()
    }
}
