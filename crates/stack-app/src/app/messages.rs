//! Errors and notices for the toast, and the GPU's name for the toolbar.

use stack_core::GpuContext;

use super::StackerApp;
use crate::notice::Notice;
use crate::ui::toast::Messages;

impl StackerApp {
    /// The GPU's name, shown on hover over the toolbar's bug icon.
    pub(super) fn gpu_name(&self) -> &str {
        self.gpu
            .as_ref()
            .map_or("No GPU renderer", GpuContext::name)
    }

    /// What the toast shows.
    pub(super) fn messages(&self) -> Messages<'_> {
        Messages {
            notice: self.notice.as_ref(),
            error: self.last_error.as_deref(),
        }
    }

    /// Shows `error` in the toast, in place of any notice, and logs it.
    pub(super) fn show_error(&mut self, error: &anyhow::Error) {
        tracing::error!("{error:#}");
        self.last_error = Some(format!("{error:#}"));
        self.notice = None;
    }

    /// Shows `notice` in the toast, such as a finished or cancelled stack, and logs it.
    pub(super) fn show_notice(&mut self, notice: String) {
        tracing::info!("{notice}");
        self.notice = Some(Notice::new(notice));
    }
}
