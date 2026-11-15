//! Errors and notices for the status bar.

use super::StackerApp;

impl StackerApp {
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
