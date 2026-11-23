//! What each stack's result badge in the library says.

use super::StackerApp;
use crate::exported_files::ExportState;
use crate::result_freshness::Freshness;
use crate::ui::result_badge::ResultBadge;

impl StackerApp {
    /// The result badge of every stack in the shown folder, by index: `None` for a
    /// stack without a result.
    pub(super) fn result_badges(&self) -> Vec<Option<ResultBadge>> {
        let stack_count = self
            .folder
            .as_ref()
            .and_then(|folder| folder.scanned())
            .map_or(0, |scanned| scanned.groups.stacks.len());
        (0..stack_count)
            .map(|stack| self.result_badge(stack))
            .collect()
    }

    /// The badge of the stack at `stack`, if it has a result: out of date first, then
    /// whether a file on disk holds it.
    fn result_badge(&self, stack: usize) -> Option<ResultBadge> {
        let freshness = self.result_freshness(stack)?;
        if freshness != Freshness::UpToDate {
            return Some(ResultBadge::OutOfDate);
        }
        let exported = self
            .stack_key(stack)
            .and_then(|key| self.exported_files.get(key));
        // Looked for on every repaint of the library: one quick file lookup per
        // exported stack, which keeps a file deleted in the Finder from counting.
        let is_on_disk =
            exported.is_some_and(|file| file.state == ExportState::Current && file.path.is_file());
        let badge = if is_on_disk {
            ResultBadge::Exported
        } else {
            ResultBadge::Cached
        };
        Some(badge)
    }
}
