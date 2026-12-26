//! Retouching the shown result: starting and leaving, its keys, and what the user
//! does in the viewer meanwhile.

use std::sync::Arc;

use anyhow::Context as _;
use eframe::egui;
use egui::{InputState, Key, Modifiers};

use super::StackerApp;
use crate::brush_settings::{BrushSettings, BrushTool};
use crate::excluded_frames;
use crate::result_display::ResultDisplay;
use crate::retouch_session::RetouchSession;
use crate::retouch_source::SourceFrames;
use crate::retouch_view::{HistoryStep, Peek};
use crate::stack_result::StoredResult;
use crate::ui::retouch_bar::{REDO_SHORTCUT, RetouchAction, UNDO_SHORTCUT};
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
            RetouchAction::Done => self.leave_retouch(),
            RetouchAction::Step(step) => self.step_retouch(step),
            RetouchAction::SetBrush(settings) => self.brush = settings,
        }
    }

    /// Keeps the retouching session in step with what is shown, and ends it once its
    /// result isn't. Call once per frame, after the shown result follows the selection.
    pub(super) fn follow_retouch(&mut self, egui_ctx: &egui::Context) {
        if !self.retouched_result_is_shown() {
            self.leave_retouch();
        }
        let Some(session) = &mut self.retouch else {
            return;
        };
        if let Err(error) = session.poll(egui_ctx) {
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
        let (escape, source_held, step) = ui.input_mut(|input| {
            // Space is held to pan, so it must not click a focused button.
            input.consume_key(Modifiers::NONE, Key::Space);
            // The brush stays as it is during a stroke.
            if !session.is_painting() {
                change_brush_on_keys(input, &mut self.brush);
            }
            (
                input.consume_key(Modifiers::NONE, Key::Escape),
                input.key_down(Key::S),
                pressed_step(input),
            )
        });
        session.peek = if source_held {
            Peek::Source
        } else {
            Peek::Result
        };
        if let Some(step) = step {
            self.step_retouch(step);
        }
        if escape {
            self.leave_retouch();
        }
    }

    /// Ends the retouching session, if any.
    pub(super) fn leave_retouch(&mut self) {
        if self.retouch.take().is_some() {
            tracing::info!("Left retouching");
        }
    }

    /// Starts retouching the shown result, or says why it can't be.
    fn start_retouch(&mut self, egui_ctx: &egui::Context) -> anyhow::Result<()> {
        let (Some(stack), Some(folder)) = (self.selected_stack(), &self.folder) else {
            return Ok(());
        };
        let frames = folder.selected_stack().map(|(frames, _)| frames);
        let (Some(frames), Some(result), Some(shown)) =
            (frames, self.results.get(stack), self.results.shown(stack))
        else {
            return Ok(());
        };
        let gpu = self.gpu.clone().context("retouching needs a GPU")?;
        let StoredResult::Cached(key) = result.stored else {
            anyhow::bail!("this result couldn't be saved to the cache, so it can't be retouched");
        };
        let placements = self
            .cache
            .placements(key)
            .context("cannot read how the frames line up; restack to retouch")?
            .filter(|placements| placements.frame_count() == result.stacked_frames.len());
        let Some(placements) = placements else {
            self.show_notice(
                "Restack this stack to retouch it: its result was made by an older version"
                    .to_owned(),
            );
            return Ok(());
        };
        let orientation = ResultDisplay::of(frames).orientation;
        // Painting updates the texture in place, so it must not be a shrunken copy.
        let upright = orientation.upright_size(result.size);
        if shown.image.texture.size() != [upright.width as usize, upright.height as usize] {
            anyhow::bail!(
                "this result is too large for the GPU to show in full, so it can't be retouched"
            );
        }
        let source_frames = SourceFrames {
            gpu,
            size: result.size,
            frames: excluded_frames::subset(frames, &result.stacked_frames).frames,
            placements: Arc::new(placements),
            orientation,
            // Three small curves.
            curves: shown.curves.clone(),
        };
        let session = RetouchSession::start(
            key,
            source_frames,
            result.stacked_frames.clone(),
            self.viewport.centre(),
            self.cache.clone(),
            egui_ctx,
        )?;
        tracing::info!("Retouching the result of Stack {}", stack + 1);
        self.retouch = Some(session);
        Ok(())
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
