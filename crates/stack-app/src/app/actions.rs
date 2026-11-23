//! The inspector's actions: what its footer shows, a running stack's progress or the
//! selection's actions with the next likely step leading, and what its buttons do.

use eframe::egui;

use super::StackerApp;
use crate::result_freshness::{Freshness, StackInputs};
use crate::stack_queue::StackQueue;
use crate::ui::action_row::ActionRow;
use crate::ui::inspector::{Footer, InspectorAction};
use crate::ui::stack_controls::RunningStack;

impl StackerApp {
    /// Does what the user asked for in the inspector.
    pub(super) fn handle_inspector_action(
        &mut self,
        action: InspectorAction,
        egui_ctx: &egui::Context,
    ) {
        match action {
            InspectorAction::Stack => self.start_stacking(egui_ctx),
            InspectorAction::Cancel => self.cancel_stacking(),
            InspectorAction::Export => self.start_export(egui_ctx),
            InspectorAction::ExcludeUnusedFrames => self.exclude_unused_frames(),
            InspectorAction::ChooseOutputFolder => self.choose_output_folder(),
            InspectorAction::ShowInFinder => {
                if let Some(stack) = self.selected_stack() {
                    self.show_export_in_finder(stack);
                }
            }
        }
    }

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

    /// Stack leads until every selected stack has an up-to-date result; then saving
    /// them is the next step.
    fn action_row(&self) -> ActionRow {
        let stack = self.stack_offer();
        let Some(export) = self.export_offer() else {
            return ActionRow {
                lead: stack,
                other: None,
            };
        };
        let all_up_to_date = self
            .target_stacks()
            .into_iter()
            .all(|stack| self.result_freshness(stack) == Some(Freshness::UpToDate));
        if all_up_to_date {
            ActionRow {
                lead: export,
                other: Some(stack),
            }
        } else {
            ActionRow {
                lead: stack,
                other: Some(export),
            }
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
