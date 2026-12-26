//! What the inspector shows about the selected library entry.

use super::StackerApp;
use crate::display_text::{display_name, format_capture_time, stack_title};
use crate::opened_folder::FolderContents;
use crate::result_freshness::Freshness;
use crate::scanned_folder::ScannedFolder;
use crate::selected_entries::SelectedEntries;
use crate::selection::Selection;
use crate::ui::result_rows::ResultState;
use crate::ui::selection_details::Details;

impl StackerApp {
    /// The details of the selected stack or single image, if one is selected, or a
    /// summary when several are.
    pub(super) fn selection_details(&self) -> Option<Details> {
        let folder = self.folder.as_ref()?;
        let FolderContents::Scanned(scanned) = &folder.contents else {
            return None;
        };
        if folder.selected_stacks.is_several() {
            return Some(self.stacks_summary(&folder.selected_stacks, scanned));
        }
        if folder.selected_singles.is_several() {
            return Some(singles_summary(&folder.selected_singles, scanned));
        }
        match folder.selection? {
            Selection::StackFrame { stack, .. } => {
                let frames = &scanned.groups.stacks.get(stack)?.frames;
                let excluded = scanned.excluded(stack)?;
                // A bracket keeps exposure fixed, so the first frame speaks for all of them.
                let first = frames.first()?;
                let name = self.stack_name(stack);
                Some(Details::Stack {
                    title: stack_title(stack + 1, name),
                    frame_count: frames.len(),
                    included_count: excluded.included_count(frames.len()),
                    info: first.info.clone(),
                    result: self.result_state(stack),
                })
            }
            Selection::Single(index) => {
                let frame = scanned.groups.singles.get(index)?;
                Some(Details::Single {
                    name: display_name(&frame.path).into_owned(),
                    info: frame.info.clone(),
                })
            }
        }
    }

    /// A summary of the `selected` stacks of `scanned`: how many, their frames, and how
    /// many have a result and an exported file holding it.
    fn stacks_summary(&self, selected: &SelectedEntries, scanned: &ScannedFolder) -> Details {
        let frame_count = selected
            .iter()
            .filter_map(|stack| scanned.groups.stacks.get(stack))
            .map(|stack| stack.frames.len())
            .sum();
        let stacked: Vec<usize> = selected
            .iter()
            .filter(|&stack| self.results.get(stack).is_some())
            .collect();
        let exported_count = stacked
            .iter()
            .filter(|&&stack| self.is_exported(stack))
            .count();
        Details::Stacks {
            stack_count: selected.len(),
            frame_count,
            stacked_count: stacked.len(),
            exported_count,
        }
    }

    /// Whether the stack at `stack` is being stacked, or has a result.
    fn result_state(&self, stack: usize) -> ResultState {
        if self
            .stack_run
            .as_ref()
            .is_some_and(|run| run.stack == stack)
        {
            return ResultState::Stacking;
        }
        match self.results.get(stack) {
            Some(result) => ResultState::Stacked {
                size: result.size,
                settings: result.settings,
                stacked_count: result.stacked_frames.len(),
                // Only a folder that isn't scanned gives no answer, and then nothing changed.
                freshness: self.result_freshness(stack).unwrap_or(Freshness::UpToDate),
                saved: self.saved_state(stack),
            },
            None => ResultState::NotStacked,
        }
    }
}

/// A summary of the `selected` single images of `scanned`: how many, and when the first
/// of them was taken.
fn singles_summary(selected: &SelectedEntries, scanned: &ScannedFolder) -> Details {
    let first = selected
        .iter()
        .find_map(|index| scanned.groups.singles.get(index));
    Details::Singles {
        count: selected.len(),
        since: first.map(|frame| format_capture_time(frame.info.capture_time)),
    }
}
