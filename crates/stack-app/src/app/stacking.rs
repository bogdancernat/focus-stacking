//! Starting, following and stopping a stack run from the app.

use eframe::egui;

use super::StackerApp;
use crate::selection::Selection;
use crate::stack_result::{ResultView, StackResult};
use crate::stack_run::{RunOutcome, StackRun};
use crate::thumbnails;
use crate::ui::stack_controls::StackButton;
use crate::view_mode::ViewMode;

impl StackerApp {
    /// What the Stack button can do, given the selection and any running stack.
    pub(super) fn stack_button(&self) -> StackButton {
        if let Some(run) = &self.stack_run {
            return StackButton::Running {
                progress: run.progress(),
                cancelling: run.is_cancelling(),
            };
        }
        if self.gpu.is_none() {
            return StackButton::Unavailable("Stacking needs a GPU, and none was found");
        }
        match self.folder.as_ref().and_then(|folder| folder.selection) {
            Some(Selection::StackFrame { .. }) => StackButton::Ready,
            Some(Selection::Single(_)) => {
                StackButton::Unavailable("Single images can be previewed, but not stacked")
            }
            None => StackButton::Unavailable("Select a stack in the library first"),
        }
    }

    /// Starts stacking the selected stack with the inspector's settings.
    pub(super) fn start_stacking(&mut self, egui_ctx: &egui::Context) {
        let (Some(gpu), Some(folder)) = (&self.gpu, &self.folder) else {
            return;
        };
        let Some(Selection::StackFrame { stack, .. }) = folder.selection else {
            return;
        };
        let Some((frames, _)) = folder.selected_stack() else {
            return;
        };
        // A stack's frame list holds only paths and capture info, so cloning it is cheap.
        let run = StackRun::start(gpu.clone(), stack, frames.clone(), self.settings, egui_ctx);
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

    /// What the viewer's Result mode can show for the selected stack, if anything.
    pub(super) fn result_view(&self) -> Option<ResultView<'_>> {
        let Some(Selection::StackFrame { stack, .. }) = self.folder.as_ref()?.selection else {
            return None;
        };
        if let Some(run) = self.stack_run.as_ref().filter(|run| run.stack == stack) {
            return Some(ResultView::Live(run.live_result()));
        }
        let result = self
            .result
            .as_ref()
            .filter(|result| result.stack == stack)?;
        Some(ResultView::Final {
            image: &result.texture,
            depth: &result.depth,
        })
    }

    /// Asks the running stack, if any, to stop.
    pub(super) fn cancel_stacking(&mut self) {
        if let Some(run) = &mut self.stack_run {
            run.cancel();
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
        match outcome {
            RunOutcome::Finished { stacked, took } => {
                let texture = thumbnails::upload(egui_ctx, "stack result", &stacked.preview);
                let depth = thumbnails::upload(egui_ctx, "depth map", &stacked.depth_preview);
                self.result = Some(StackResult {
                    stack,
                    texture,
                    depth,
                });
                self.show_notice(format!(
                    "Stacked into {} in {took:.1?}",
                    stacked.output.image.size()
                ));
            }
            RunOutcome::Cancelled => self.show_notice("Stacking cancelled".to_owned()),
            RunOutcome::Failed(error) => self.show_error(&error),
        }
    }
}
