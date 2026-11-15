//! Runs one long task on its own thread and hands its progress and result to the UI.
//!
//! The UI thread must never block, so decoding, aligning and stacking all run
//! through a [`BackgroundJob`].

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use anyhow::{Context as _, anyhow};
use eframe::egui;
use stack_core::{CancelToken, JobContext, Progress};

/// A message from the job thread to the UI thread.
enum Message<T> {
    Progress(Progress),
    Finished(anyhow::Result<T>),
}

/// A task running on its own thread, producing a `T`.
///
/// Call [`BackgroundJob::poll`] once per frame. Once it returns `Some`, the job
/// is over and should be dropped. Dropping an unfinished job asks it to cancel.
pub struct BackgroundJob<T> {
    cancel: CancelToken,
    messages: Receiver<Message<T>>,
    progress: Option<Progress>,
}

impl<T: Send + 'static> BackgroundJob<T> {
    /// Starts `work` on a new thread named `name`.
    ///
    /// Every progress report and the final result trigger a repaint, so the UI
    /// updates without redrawing continuously.
    pub fn spawn(
        name: &str,
        egui_ctx: &egui::Context,
        work: impl FnOnce(&JobContext) -> anyhow::Result<T> + Send + 'static,
    ) -> anyhow::Result<Self> {
        let (sender, messages) = mpsc::channel();
        let cancel = CancelToken::new();

        let job_context = {
            let sender = sender.clone();
            let egui_ctx = egui_ctx.clone();
            JobContext::new(cancel.clone(), move |progress| {
                // A send error means the UI dropped the job, so nobody needs the report.
                let _ = sender.send(Message::Progress(progress));
                egui_ctx.request_repaint();
            })
        };

        let egui_ctx = egui_ctx.clone();
        thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                let result = work(&job_context);
                let _ = sender.send(Message::Finished(result));
                egui_ctx.request_repaint();
            })
            .with_context(|| format!("starting background job `{name}`"))?;

        Ok(Self {
            cancel,
            messages,
            progress: None,
        })
    }
}

impl<T> BackgroundJob<T> {
    /// Applies all pending progress reports and returns the result once the job has finished.
    pub fn poll(&mut self) -> Option<anyhow::Result<T>> {
        loop {
            match self.messages.try_recv() {
                Ok(Message::Progress(progress)) => self.progress = Some(progress),
                Ok(Message::Finished(result)) => return Some(result),
                Err(TryRecvError::Empty) => return None,
                // Every sender is gone without a result: the job thread panicked.
                Err(TryRecvError::Disconnected) => {
                    return Some(Err(anyhow!("background job stopped unexpectedly")));
                }
            }
        }
    }

    /// The most recent progress report, if one has arrived.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "first shown by the status bar during stacking")
    )]
    pub fn progress(&self) -> Option<Progress> {
        self.progress
    }

    /// Asks the job to stop at its next cancellation check.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "first used by the Cancel button (task 5.2)")
    )]
    pub fn cancel(&self) {
        self.cancel.cancel();
    }
}

impl<T> Drop for BackgroundJob<T> {
    fn drop(&mut self) {
        // Never join the thread here: dropping must not block the UI.
        self.cancel.cancel();
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use stack_core::Stage;

    use super::*;

    /// Polls until the job finishes. Fails after a few seconds instead of hanging.
    fn wait_for<T>(job: &mut BackgroundJob<T>) -> anyhow::Result<T> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(result) = job.poll() {
                return result;
            }
            assert!(Instant::now() < deadline, "job did not finish within 5 s");
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn delivers_progress_then_result() {
        let ctx = egui::Context::default();
        let mut job = BackgroundJob::spawn("test", &ctx, |job| {
            job.report(Progress::new(Stage::Decoding, 1, 2));
            Ok(42)
        })
        .unwrap();

        assert_eq!(wait_for(&mut job).unwrap(), 42);
        assert_eq!(job.progress(), Some(Progress::new(Stage::Decoding, 1, 2)));
    }

    #[test]
    fn cancel_stops_the_running_job() {
        let ctx = egui::Context::default();
        let mut job = BackgroundJob::<()>::spawn("test", &ctx, |job| {
            loop {
                job.check_cancelled()?;
                thread::sleep(Duration::from_millis(1));
            }
        })
        .unwrap();

        job.cancel();

        let error = wait_for(&mut job).unwrap_err();
        assert!(
            error.is::<stack_core::Cancelled>(),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn reports_a_panicking_job_as_an_error() {
        let ctx = egui::Context::default();
        let mut job = BackgroundJob::<()>::spawn("test", &ctx, |_| panic!("boom")).unwrap();

        assert!(wait_for(&mut job).is_err());
    }
}
