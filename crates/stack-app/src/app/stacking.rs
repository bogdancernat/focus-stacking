//! Starting, following and stopping a stack run from the app.

use std::time::Duration;

use eframe::egui;

use super::StackerApp;
use crate::excluded_frames::MIN_STACKED_FRAMES;
use crate::selection::Selection;
use crate::stack_result::{ResultView, StackResult};
use crate::stack_run::{RunOutcome, StackRun, Stacked};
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
            Some(Selection::StackFrame { stack, .. }) => self.stack_button_for(stack),
            Some(Selection::Single(_)) => {
                StackButton::Unavailable("Single images can be previewed, but not stacked")
            }
            None => StackButton::Unavailable("Select a stack in the library first"),
        }
    }

    /// Whether the stack at `stack` has enough frames left in to be stacked.
    fn stack_button_for(&self, stack: usize) -> StackButton {
        let included = self
            .folder
            .as_ref()
            .and_then(|folder| folder.scanned()?.stack_request(stack))
            .map_or(0, |request| request.stacked_frames.len());
        if included < MIN_STACKED_FRAMES {
            return StackButton::Unavailable(
                "At least 2 frames must be included. Right-click a frame in the filmstrip \
                to include it.",
            );
        }
        StackButton::Ready
    }

    /// Starts stacking the selected stack's included frames with the inspector's settings.
    pub(super) fn start_stacking(&mut self, egui_ctx: &egui::Context) {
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

    /// What the viewer's Result mode can show for the selected stack, if anything.
    pub(super) fn result_view(&self) -> Option<ResultView<'_>> {
        let stack = self.selected_stack()?;
        if let Some(run) = self.stack_run.as_ref().filter(|run| run.stack == stack) {
            return Some(ResultView::Live(run.live_result()));
        }
        self.selected_result()?;
        let Some(shown) = self.results.shown(stack) else {
            return Some(ResultView::Loading);
        };
        Some(ResultView::Final {
            image: &shown.image,
            depth: &shown.depth,
        })
    }

    /// Keeps the viewer's result in step with the selected stack. Call once per frame.
    pub(super) fn follow_selected_result(&mut self, egui_ctx: &egui::Context) {
        let selected = self.selected_stack();
        if let Err(error) = self
            .results
            .follow_selection(selected, &self.cache, egui_ctx)
        {
            self.show_error(&error);
        }
    }

    /// The index of the selected stack, if a stack is selected.
    pub(super) fn selected_stack(&self) -> Option<usize> {
        match self.folder.as_ref()?.selection? {
            Selection::StackFrame { stack, .. } => Some(stack),
            Selection::Single(_) => None,
        }
    }

    /// The selected stack's finished result, if it has one.
    pub(super) fn selected_result(&self) -> Option<&StackResult> {
        self.results.get(self.selected_stack()?)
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
                self.keep_result(stack, stacked, took, egui_ctx)
            }
            RunOutcome::Cancelled => self.show_notice("Stacking cancelled".to_owned()),
            RunOutcome::Failed(error) => self.show_error(&error),
        }
    }

    /// Keeps the result of the stack at `stack`, and shows it if that stack is selected.
    fn keep_result(
        &mut self,
        stack: usize,
        stacked: Stacked,
        took: Duration,
        egui_ctx: &egui::Context,
    ) {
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
        if self.selected_stack() == Some(stack) {
            self.results.show(stack, &previews, egui_ctx);
        }
        if let Some(error) = cache_error {
            self.show_error(&error);
        }
        self.show_notice(format!("Stacked into {size} in {took:.1?}"));
    }
}
