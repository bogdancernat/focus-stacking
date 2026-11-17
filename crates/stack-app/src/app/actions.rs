//! The inspector footer: a running stack's progress, or the selection's actions with
//! the next likely step leading.

use super::StackerApp;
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

    /// Stack leads until the selected stack has a result; then saving it is the next step.
    fn action_row(&self) -> ActionRow {
        let stack = self.stack_offer();
        match self.export_offer() {
            Some(export) => ActionRow {
                lead: export,
                other: Some(stack),
            },
            None => ActionRow {
                lead: stack,
                other: None,
            },
        }
    }
}
