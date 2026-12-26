//! Starting, following and stopping a stack run from the app.

use std::time::Duration;

use eframe::egui;

use super::StackerApp;
use crate::confirmation::Confirmation;
use crate::selection::Selection;
use crate::stack_queue::RunEnd;
use crate::stack_result::StackResult;
use crate::stack_run::{RunOutcome, StackRun};
use crate::stacked::Stacked;
use crate::view_mode::ViewMode;

impl StackerApp {
    /// Starts stacking the selected stack's included frames with the inspector's
    /// settings. With several stacks selected, stacks those that need it one after another.
    pub(super) fn start_stacking(&mut self, egui_ctx: &egui::Context) {
        if self.several_stacks_selected() {
            let stacks = self.stacks_to_stack();
            if self.confirm_losing_retouches(&stacks, "Restack") == Confirmation::Cancelled {
                return;
            }
            self.start_batch(stacks, egui_ctx);
            return;
        }
        let selected: Vec<usize> = self.selected_stack().into_iter().collect();
        if self.confirm_losing_retouches(&selected, "Restack") == Confirmation::Cancelled {
            return;
        }
        let (Some(gpu), Some(folder)) = (&self.gpu, &self.folder) else {
            return;
        };
        let Some(Selection::StackFrame { stack, .. }) = folder.selection else {
            return;
        };
        let Some(request) = folder
            .scanned()
            .and_then(|scanned| scanned.stack_request(stack))
        else {
            return;
        };
        let cache = self.cache.clone();
        let run = StackRun::start(gpu.clone(), request, self.settings, cache, egui_ctx);
        match run {
            Ok(run) => {
                self.stack_run = Some(run);
                // Show the live result as it builds up.
                self.view = ViewMode::Result;
                self.last_error = None;
                self.notice = None;
            }
            Err(error) => self.show_error(&error),
        }
    }

    /// Asks the running stack, if any, to stop, and drops the stacks Stack All has
    /// waiting.
    pub(super) fn cancel_stacking(&mut self) {
        if let Some(run) = &mut self.stack_run {
            run.cancel();
        }
        if let Some(queue) = &mut self.queue {
            queue.cancel();
        }
    }

    /// Picks up the running stack's progress, and its outcome once it ends.
    pub(super) fn poll_stack_run(&mut self, egui_ctx: &egui::Context) {
        let Some(run) = &mut self.stack_run else {
            return;
        };
        let Some(outcome) = run.poll(egui_ctx) else {
            return;
        };
        let stack = run.stack;
        self.stack_run = None;
        let end = match outcome {
            RunOutcome::Finished { stacked, took } => {
                self.keep_result(stack, *stacked, took, egui_ctx)
            }
            RunOutcome::Cancelled => {
                self.show_notice("Stacking cancelled".to_owned());
                RunEnd::Cancelled
            }
            RunOutcome::Failed(error) => {
                self.show_error(&error.context(format!("Stack {}", stack + 1)));
                RunEnd::Failed
            }
        };
        self.continue_batch(end, egui_ctx);
    }

    /// Keeps the result of the stack at `stack`, and shows it if that stack is selected.
    /// Returns whether it counts as stacked: a TIFF that couldn't be saved fails it.
    fn keep_result(
        &mut self,
        stack: usize,
        stacked: Stacked,
        took: Duration,
        egui_ctx: &egui::Context,
    ) -> RunEnd {
        let Stacked {
            previews,
            size,
            settings,
            stacked_frames,
            stored,
            cache_error,
        } = stacked;
        self.results.insert(StackResult {
            stack,
            size,
            settings,
            stacked_frames,
            stored,
        });
        self.mark_export_stale(stack);
        self.forget_result_thumbnail(stack);
        if self.selected_stack() == Some(stack) {
            self.results.show(stack, previews, egui_ctx);
        }
        if let Some(error) = cache_error {
            self.show_error(&error);
        }
        self.show_notice(format!("Stacked into {size} in {took:.1?}"));
        RunEnd::Stacked
    }
}
