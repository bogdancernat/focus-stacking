//! Retouching the shown result: following it and leaving, its keys, and what the user
//! does in the viewer meanwhile.

use eframe::egui;
use egui::{Event, InputState, Key, Modifiers};

use super::StackerApp;
use crate::brush_settings::{BrushSettings, BrushTool};
use crate::retouch_view::{HistoryStep, Peek};
use crate::stack_result::StoredResult;
use crate::ui::retouch_bar::{HIGHLIGHT_KEY, REDO_SHORTCUT, RetouchAction, UNDO_SHORTCUT};
use crate::view_mode::{ViewMode, ViewerLayout};

impl StackerApp {
    /// Does what the user asked for with the Retouch button or in the retouch bar.
    pub(super) fn handle_retouch_action(
        &mut self,
        action: RetouchAction,
        egui_ctx: &egui::Context,
    ) {
        match action {
            RetouchAction::Start => {
                if let Err(error) = self.start_retouch(egui_ctx) {
                    self.show_error(&error);
                }
            }
            RetouchAction::Done => self.leave_retouch(egui_ctx),
            RetouchAction::Step(step) => self.step_retouch(step),
            RetouchAction::Reset => self.reset_retouches(),
            RetouchAction::SetBrush(settings) => self.brush = settings,
            RetouchAction::Highlight(highlight) => {
                if let Some(session) = &mut self.retouch {
                    session.overlays.highlight = highlight;
                }
            }
        }
    }

    /// Keeps the retouching session in step with what is shown, and ends it once its
    /// result isn't. Call once per frame, after the shown result follows the selection.
    pub(super) fn follow_retouch(&mut self, egui_ctx: &egui::Context) {
        if !self.retouched_result_is_shown() {
            self.leave_retouch(egui_ctx);
        }
        let Some(session) = &mut self.retouch else {
            return;
        };
        if let Err(error) = session.poll(self.brush.tool, egui_ctx) {
            self.show_error(&error);
        }
    }

    /// Handles the keys of the retouching mode. Runs before any panel, so a focused
    /// button never also takes them.
    pub(super) fn handle_retouch_keys(&mut self, ui: &egui::Ui) {
        let Some(session) = &mut self.retouch else {
            return;
        };
        // While a stack is being renamed, they are typed into its name.
        if ui.ctx().text_edit_focused() {
            session.peek = Peek::Result;
            return;
        }
        let (escape, source_held, highlight_toggled, step) = ui.input_mut(|input| {
            // Space is held to pan, so it must not click a focused button.
            input.consume_key(Modifiers::NONE, Key::Space);
            // The brush stays as it is during a stroke.
            if !session.is_painting() {
                change_brush_on_keys(input, &mut self.brush);
            }
            (
                input.consume_key(Modifiers::NONE, Key::Escape),
                input.key_down(Key::S),
                pressed_highlight_key(input),
                pressed_step(input),
            )
        });
        session.peek = if source_held {
            Peek::Source
        } else {
            Peek::Result
        };
        if highlight_toggled {
            session.overlays.highlight = session.overlays.highlight.toggled();
        }
        if let Some(step) = step {
            self.step_retouch(step);
        }
        if escape {
            self.leave_retouch(ui.ctx());
        }
    }

    /// Ends the retouching session, if any, keeping what was retouched.
    pub(super) fn leave_retouch(&mut self, egui_ctx: &egui::Context) {
        self.finish_stroke();
        let Some(session) = self.retouch.take() else {
            return;
        };
        tracing::info!("Left retouching");
        if session.changed {
            self.refresh_retouched(session, egui_ctx);
        }
    }

    /// Whether the viewer shows the result being retouched.
    fn retouched_result_is_shown(&self) -> bool {
        let (Some(session), Some(stack)) = (&self.retouch, self.selected_stack()) else {
            return false;
        };
        let same_result = self.results.get(stack).is_some_and(
            |result| matches!(result.stored, StoredResult::Cached(key) if key == session.key),
        );
        let restacking = self
            .stack_run
            .as_ref()
            .is_some_and(|run| run.stack == stack);
        same_result
            && !self.shows_pile()
            && !restacking
            && self.results.shown(stack).is_some()
            && self.view == ViewMode::Result
            && self.layout == ViewerLayout::Image
    }
}

/// The step through the strokes a shortcut asks for.
fn pressed_step(input: &mut InputState) -> Option<HistoryStep> {
    // Redo first: undo's shortcut would match with Shift held too.
    if input.consume_shortcut(&REDO_SHORTCUT) {
        Some(HistoryStep::Redo)
    } else if input.consume_shortcut(&UNDO_SHORTCUT) {
        Some(HistoryStep::Undo)
    } else {
        None
    }
}

/// Changes `brush` as the keys pressed ask: its size, or painting and erasing.
fn change_brush_on_keys(input: &mut InputState, brush: &mut BrushSettings) {
    if input.consume_key(Modifiers::NONE, Key::OpenBracket) {
        brush.shrink();
    }
    if input.consume_key(Modifiers::NONE, Key::CloseBracket) {
        brush.grow();
    }
    if input.consume_key(Modifiers::NONE, Key::B) {
        brush.tool = BrushTool::Paint;
    }
    if input.consume_key(Modifiers::NONE, Key::E) {
        brush.tool = BrushTool::Erase;
    }
}

/// Whether the key that toggles the focus highlight was just pressed. Holding it down
/// counts once, so the highlight doesn't flicker.
fn pressed_highlight_key(input: &InputState) -> bool {
    input.events.iter().any(|event| {
        matches!(
            event,
            Event::Key {
                key: HIGHLIGHT_KEY,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
                ..
            }
        )
    })
}
