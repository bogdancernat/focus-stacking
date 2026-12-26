//! Following the shown folder's stacks when they are deleted or its files change on disk.

use eframe::egui;

use super::StackerApp;
use crate::stack_moves::StackMoves;
use crate::ui::stack_rename::StackRename;

impl StackerApp {
    /// Moves everything that refers to a stack by index to the index the stack has now.
    /// Stops stacking a stack that is gone or whose files changed.
    pub(super) fn follow_moves(&mut self, moves: &StackMoves, egui_ctx: &egui::Context) {
        self.results.follow_moves(moves);
        // Retouching a stack that is gone ends by itself, as its result isn't shown any more.
        if let Some(session) = &mut self.retouch
            && let Some(stack) = moves.new_index(session.stack)
        {
            session.stack = stack;
        }
        StackRename::follow_moves(egui_ctx, moves);

        if let Some(mut run) = self.stack_run.take() {
            match moves.new_index(run.stack) {
                Some(stack) => {
                    run.stack = stack;
                    self.stack_run = Some(run);
                }
                // Dropping the run cancels it.
                None => self.show_notice(format!(
                    "Stopped stacking Stack {}: its files changed",
                    run.stack + 1
                )),
            }
        }
        self.batch_after_moves(moves, egui_ctx);
    }
}
