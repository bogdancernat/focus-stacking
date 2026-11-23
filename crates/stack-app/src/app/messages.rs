//! Errors and notices for the toast, what the user does in it, and the GPU's name for
//! the toolbar.

use stack_core::GpuContext;

use super::StackerApp;
use crate::finder::FinderItem;
use crate::notice::Notice;
use crate::ui::toast::{Messages, ToastAction};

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

    /// Shows `notice` in the toast with a Show in Finder button for `item`, and logs it.
    pub(super) fn show_finder_notice(&mut self, notice: String, item: FinderItem) {
        tracing::info!("{notice}");
        self.notice = Some(Notice::new(notice).with_finder(item));
    }

    pub(super) fn handle_toast_action(&mut self, action: ToastAction) {
        match action {
            ToastAction::DismissError => self.last_error = None,
            ToastAction::KeepNotice => {
                if let Some(notice) = &mut self.notice {
                    notice.keep_showing();
                }
            }
            ToastAction::ShowInFinder => {
                let shown = self
                    .notice
                    .as_ref()
                    .and_then(Notice::finder)
                    .map(FinderItem::show);
                if let Some(Err(error)) = shown {
                    self.show_error(&error);
                }
            }
        }
    }
}
