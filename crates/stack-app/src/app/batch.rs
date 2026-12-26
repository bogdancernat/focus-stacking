//! Stacking several selected stacks one after another, as Stack does when several
//! are selected. Stacking saves no files; Export does that afterwards.

use anyhow::Context as _;
use eframe::egui;

use super::StackerApp;
use crate::excluded_frames::MIN_STACKED_FRAMES;
use crate::stack_moves::StackMoves;
use crate::stack_queue::{RunEnd, StackQueue};
use crate::stack_run::StackRun;

impl StackerApp {
    /// Starts stacking `stacks`, by index, one after another.
    pub(super) fn start_batch(&mut self, stacks: Vec<usize>, egui_ctx: &egui::Context) {
        tracing::info!("Stacking {} stacks one after another", stacks.len());
        self.queue = Some(StackQueue::new(stacks));
        self.last_error = None;
        self.notice = None;
        self.start_next_in_batch(egui_ctx);
    }

    /// Counts how the batch's running stack ended, then starts the next one. Does
    /// nothing outside a batch. Call whenever a stack run ends.
    pub(super) fn continue_batch(&mut self, end: RunEnd, egui_ctx: &egui::Context) {
        let Some(queue) = &mut self.queue else {
            return;
        };
        queue.record(end);
        self.start_next_in_batch(egui_ctx);
    }

    /// Follows the removal of the stack at `removed` from the folder. If the batch's
    /// running stack was removed, its run is gone, so the next stack starts.
    pub(super) fn batch_after_stack_removed(&mut self, removed: usize, egui_ctx: &egui::Context) {
        let Some(queue) = &mut self.queue else {
            return;
        };
        queue.after_stack_removed(removed);
        self.replace_lost_run(egui_ctx);
    }

    /// Follows a rescan of the folder, once the running stack has followed it. If that
    /// one's files changed, its run is gone, so the next stack starts.
    pub(super) fn batch_after_moves(&mut self, moves: &StackMoves, egui_ctx: &egui::Context) {
        let Some(queue) = &mut self.queue else {
            return;
        };
        queue.follow_moves(moves);
        self.replace_lost_run(egui_ctx);
    }

    /// Starts the batch's next stack if the running one was dropped with its stack.
    fn replace_lost_run(&mut self, egui_ctx: &egui::Context) {
        let Some(queue) = &mut self.queue else {
            return;
        };
        if self.stack_run.is_none() {
            queue.forget_running();
            self.start_next_in_batch(egui_ctx);
        }
    }

    /// Starts the batch's next stack, counting any that can't start as failed. Ends
    /// the batch with a summary once no stack is left.
    fn start_next_in_batch(&mut self, egui_ctx: &egui::Context) {
        while let Some(queue) = &mut self.queue {
            let Some(stack) = queue.next_stack() else {
                let summary = queue.summary();
                self.queue = None;
                self.show_notice(summary);
                return;
            };
            match self.start_batch_run(stack, egui_ctx) {
                Ok(run) => {
                    self.stack_run = Some(run);
                    return;
                }
                Err(error) => {
                    self.show_error(&error);
                    if let Some(queue) = &mut self.queue {
                        queue.record(RunEnd::Failed);
                    }
                }
            }
        }
    }

    /// Starts stacking the stack at `stack` with the inspector's settings.
    fn start_batch_run(&self, stack: usize, egui_ctx: &egui::Context) -> anyhow::Result<StackRun> {
        let number = stack + 1;
        let gpu = self.gpu.as_ref().context("stacking needs a GPU")?;
        let request = self
            .folder
            .as_ref()
            .and_then(|folder| folder.scanned()?.stack_request(stack))
            .with_context(|| format!("Stack {number} is gone"))?;
        if request.stacked_frames.len() < MIN_STACKED_FRAMES {
            anyhow::bail!("Stack {number} has fewer than 2 frames included, so it was skipped");
        }
        let cache = self.cache.clone();
        StackRun::start(gpu.clone(), request, self.settings, cache, egui_ctx)
            .with_context(|| format!("cannot start Stack {number}"))
    }
}
