//! Counting what the shown folder holds, for its entry in the library.

use super::StackerApp;
use crate::folder_summaries::FolderSummary;

impl StackerApp {
    /// Records what the shown folder holds, once it is scanned. Call once per frame,
    /// so the counts follow stacking, exports and deletions.
    pub(super) fn record_folder_summary(&mut self) {
        let Some(folder) = &self.folder else {
            return;
        };
        let Some(scanned) = folder.scanned() else {
            return;
        };
        let stacks = scanned.groups.stacks.len();
        let stacked: Vec<usize> = (0..stacks)
            .filter(|&stack| self.results.get(stack).is_some())
            .collect();
        let exported = stacked
            .iter()
            .filter(|&&stack| self.is_exported(stack))
            .count();
        let summary = FolderSummary {
            stacks,
            stacked: stacked.len(),
            exported,
        };
        self.folder_summaries.record(&folder.path, summary);
    }
}
