//! The context passed to every long-running engine function.

use std::fmt;
use std::sync::Arc;

use super::{CancelToken, Cancelled, Progress};

/// Lets a long-running function report progress and notice cancellation.
///
/// Cheap to clone, so it can be shared with `rayon` worker threads.
#[derive(Clone)]
pub struct JobContext {
    cancel: CancelToken,
    on_progress: Arc<dyn Fn(Progress) + Send + Sync>,
}

impl JobContext {
    /// Creates a context that forwards every progress report to `on_progress`.
    pub fn new(
        cancel: CancelToken,
        on_progress: impl Fn(Progress) + Send + Sync + 'static,
    ) -> Self {
        Self {
            cancel,
            on_progress: Arc::new(on_progress),
        }
    }

    /// Creates a context that ignores progress and is never cancelled.
    ///
    /// Useful for tests and command-line runs.
    pub fn detached() -> Self {
        Self::new(CancelToken::new(), |_| {})
    }

    /// Sends a progress report to whoever started the job.
    pub fn report(&self, progress: Progress) {
        (self.on_progress)(progress);
    }

    /// Call between units of work (e.g. frames) so cancellation takes effect quickly.
    ///
    /// # Errors
    ///
    /// Returns [`Cancelled`] once cancellation has been requested.
    pub fn check_cancelled(&self) -> Result<(), Cancelled> {
        if self.cancel.is_cancelled() {
            Err(Cancelled)
        } else {
            Ok(())
        }
    }
}

// Hand-written because the progress callback has no `Debug` implementation.
impl fmt::Debug for JobContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("JobContext")
            .field("cancel", &self.cancel)
            .finish_non_exhaustive()
    }
}
