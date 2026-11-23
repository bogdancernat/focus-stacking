//! What each stack's result badge in the library says, and whether its result is
//! saved in a file.

use super::StackerApp;
use crate::exported_files::ExportState;
use crate::result_freshness::Freshness;
use crate::ui::result_badge::ResultBadge;
use crate::ui::result_rows::SavedState;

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
        let badge = match self.saved_state(stack) {
            SavedState::Exported(_) => ResultBadge::Exported,
            SavedState::NotExported | SavedState::Older(_) => ResultBadge::Cached,
        };
        Some(badge)
    }

    /// Whether a file on disk holds the current result of the stack at `stack`.
    pub(super) fn is_exported(&self, stack: usize) -> bool {
        matches!(self.saved_state(stack), SavedState::Exported(_))
    }

    /// Whether the result of the stack at `stack` is saved in a file, as the record of
    /// exports says and the file is still there.
    pub(super) fn saved_state(&self, stack: usize) -> SavedState {
        let exported = self
            .stack_key(stack)
            .and_then(|key| self.exported_files.get(key));
        // Looked for on every repaint: one quick file lookup per exported stack, which
        // keeps a file deleted in the Finder from counting.
        let Some(file) = exported.filter(|file| file.path.is_file()) else {
            return SavedState::NotExported;
        };
        match file.state {
            ExportState::Current => SavedState::Exported(file.path.clone()),
            ExportState::Stale => SavedState::Older(file.path.clone()),
        }
    }
}
