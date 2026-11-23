//! The record of exported files: keeping it in step with exports and results, and
//! showing its files in the Finder.

use anyhow::anyhow;

use super::StackerApp;
use crate::export::SavedFile;
use crate::finder::FinderItem;

impl StackerApp {
    /// Records the files an export wrote, each as holding its stack's current result.
    pub(super) fn record_exports(&mut self, saved: &[SavedFile]) {
        for file in saved {
            let Some(key) = file.key else {
                tracing::warn!(
                    "Not recording {}: its stack's files can't be read",
                    file.path.display()
                );
                continue;
            };
            tracing::info!(
                "Recorded the export of stack {key} to {}",
                file.path.display()
            );
            self.exported_files.record(key, file.path.clone());
        }
    }

    /// Shows the file the stack at `stack` was last exported to in the Finder.
    pub(super) fn show_export_in_finder(&mut self, stack: usize) {
        let exported = self
            .stack_key(stack)
            .and_then(|key| self.exported_files.get(key));
        let shown = match exported {
            Some(file) => FinderItem::File(file.path.clone()).show(),
            None => Err(anyhow!("Stack {} has not been exported", stack + 1)),
        };
        if let Err(error) = shown {
            self.show_error(&error);
        }
    }

    /// Records that the result of the stack at `stack` changed, by a restack or its
    /// removal, so the file it was exported to, if any, holds an older one.
    pub(super) fn mark_export_stale(&mut self, stack: usize) {
        let Some(key) = self.stack_key(stack) else {
            return;
        };
        if let Some(path) = self.exported_files.mark_stale(key) {
            tracing::info!(
                "Stack {}'s export {} is now older than its result",
                stack + 1,
                path.display()
            );
        }
    }
}
