//! Starting, following and stopping a stack run from the app.

use std::time::Duration;

use eframe::egui;
use egui_phosphor::regular as icons;

use super::StackerApp;
use crate::display_text::display_name;
use crate::excluded_frames::MIN_STACKED_FRAMES;
use crate::selection::Selection;
use crate::stack_queue::RunEnd;
use crate::stack_result::StackResult;
use crate::stack_run::{RunOutcome, StackRun};
use crate::stacked::Stacked;
use crate::ui::action_row::{Availability, Offer, RowAction};
use crate::view_mode::ViewMode;

impl StackerApp {
    /// The Stack action for the selection: Restack once it has a result.
    pub(super) fn stack_offer(&self) -> Offer {
        let (glyph, label, hint) = match self.selected_result() {
            Some(_) => (
                icons::ARROW_CLOCKWISE,
                "Restack",
                "Stack the selected stack again, replacing its result",
            ),
            None => (icons::STACK, "Stack", "Stack the selected stack"),
        };
        Offer {
            action: RowAction::Stack,
            glyph,
            label: label.to_owned(),
            hint: hint.to_owned(),
            availability: self.stack_availability(),
        }
    }

    /// Whether the selection can be stacked now, given the GPU and what is selected.
    fn stack_availability(&self) -> Availability {
        if self.gpu.is_none() {
            return Availability::Unavailable("Stacking needs a GPU, and none was found");
        }
        match self.folder.as_ref().and_then(|folder| folder.selection) {
            Some(Selection::StackFrame { stack, .. }) => self.frames_availability(stack),
            Some(Selection::Single(_)) => {
                Availability::Unavailable("Single images can be previewed, but not stacked")
            }
            None => Availability::Unavailable("Select a stack in the library first"),
        }
    }

    /// Whether the stack at `stack` has enough frames left in to be stacked.
    fn frames_availability(&self, stack: usize) -> Availability {
        let included = self
            .folder
            .as_ref()
            .and_then(|folder| folder.scanned()?.stack_request(stack))
            .map_or(0, |request| request.stacked_frames.len());
        if included < MIN_STACKED_FRAMES {
            return Availability::Unavailable(
                "At least 2 frames must be included. Right-click a frame in the filmstrip \
                to include it.",
            );
        }
        Availability::Ready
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
            exported,
        } = stacked;
        self.results.insert(StackResult {
            stack,
            size,
            settings,
            stacked_frames,
            stored,
        });
        if self.selected_stack() == Some(stack) {
            self.results.show(stack, previews, egui_ctx);
        }
        if let Some(error) = cache_error {
            self.show_error(&error);
        }
        match exported {
            None => {
                self.show_notice(format!("Stacked into {size} in {took:.1?}"));
                RunEnd::Stacked
            }
            Some(Ok(path)) => {
                self.show_notice(format!("Saved {} in {took:.1?}", display_name(&path)));
                RunEnd::Stacked
            }
            Some(Err(error)) => {
                self.show_error(&error);
                RunEnd::Failed
            }
        }
    }
}
