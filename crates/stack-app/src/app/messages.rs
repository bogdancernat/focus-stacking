//! Errors, notices and progress for the status bar.

use stack_core::GpuContext;

use super::StackerApp;
use crate::stack_queue::StackQueue;
use crate::stack_run::StackRun;
use crate::ui::status_bar::Status;

impl StackerApp {
    /// The GPU's name, for the status bar.
    pub(super) fn gpu_name(&self) -> &str {
        self.gpu
            .as_ref()
            .map_or("No GPU renderer", GpuContext::name)
    }

    /// What the status bar reports besides the GPU.
    pub(super) fn status(&self) -> Status<'_> {
        Status {
            progress: self.stack_run.as_ref().and_then(StackRun::progress),
            queue: self.queue.as_ref().map(StackQueue::position),
            last_error: self.last_error.as_deref(),
            notice: self.notice.as_deref(),
        }
    }

    /// Shows `error` in the status bar, in place of any notice, and logs it.
    pub(super) fn show_error(&mut self, error: &anyhow::Error) {
        tracing::error!("{error:#}");
        self.last_error = Some(format!("{error:#}"));
        self.notice = None;
    }

    /// Shows `notice` in the status bar, such as a finished or cancelled stack, and logs it.
    pub(super) fn show_notice(&mut self, notice: String) {
        tracing::info!("{notice}");
        self.notice = Some(notice);
    }
}
