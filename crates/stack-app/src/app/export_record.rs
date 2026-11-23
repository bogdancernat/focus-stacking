//! Keeping the record of exported files in step with exports and results.

use super::StackerApp;
use crate::export::SavedFile;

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
