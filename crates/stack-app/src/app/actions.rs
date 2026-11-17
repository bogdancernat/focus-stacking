//! The inspector footer: a running stack's progress, or the selection's actions with
//! the next likely step leading.

use super::StackerApp;
use crate::result_freshness::{Freshness, StackInputs};
use crate::stack_queue::StackQueue;
use crate::ui::action_row::ActionRow;
use crate::ui::inspector::Footer;
use crate::ui::stack_controls::RunningStack;

impl StackerApp {
    /// What the inspector's footer shows: the running stack, or the selection's actions.
    pub(super) fn inspector_footer(&self) -> Footer {
        if let Some(run) = &self.stack_run {
            return Footer::Running(RunningStack {
                progress: run.progress(),
                queue: self.queue.as_ref().map(StackQueue::position),
                cancelling: run.is_cancelling(),
            });
        }
        Footer::Actions(self.action_row())
    }

    /// Stack leads until the selected stack has a result; then saving it is the next
    /// step, unless the result is out of date and restacking it is.
    fn action_row(&self) -> ActionRow {
        let stack = self.stack_offer();
        let Some(export) = self.export_offer() else {
            return ActionRow {
                lead: stack,
                other: None,
            };
        };
        let freshness = self
            .selected_stack()
            .and_then(|stack| self.result_freshness(stack));
        match freshness {
            Some(Freshness::UpToDate) | None => ActionRow {
                lead: export,
                other: Some(stack),
            },
            Some(_) => ActionRow {
                lead: stack,
                other: Some(export),
            },
        }
    }

    /// Whether the result of the stack at `stack` matches what stacking it now would
    /// make, if it has a result.
    pub(super) fn result_freshness(&self, stack: usize) -> Option<Freshness> {
        let result = self.results.get(stack)?;
        let scanned = self.folder.as_ref()?.scanned()?;
        let frame_count = scanned.groups.stacks.get(stack)?.frames.len();
        let included = scanned.excluded(stack)?.included(frame_count);
        let stacked_with = StackInputs {
            settings: &result.settings,
            frames: &result.stacked_frames,
        };
        let now = StackInputs {
            settings: &self.settings,
            frames: &included,
        };
        Some(Freshness::of(stacked_with, now))
    }
}
