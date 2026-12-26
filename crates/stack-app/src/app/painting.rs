//! Painting on the result being retouched, and showing what changed.

use stack_core::ChangedArea;

use super::StackerApp;
use crate::retouch_view::HistoryStep;
use crate::ui::brush_canvas::{BrushContact, CanvasGesture};

impl StackerApp {
    /// Does what the user did on the image this frame, if anything, while retouching.
    /// Call once per frame, so a stroke ends even if the image goes from under it.
    pub(super) fn follow_canvas_gesture(&mut self, gesture: Option<CanvasGesture>) {
        let Some(session) = &mut self.retouch else {
            return;
        };
        match gesture {
            None => self.finish_stroke(),
            Some(CanvasGesture::PickSource(point)) => session.pick_sharpest_at(point),
            Some(CanvasGesture::Paint {
                brush,
                points,
                contact,
            }) => {
                let changes = session.paint(self.brush.tool, brush, &points);
                self.show_retouch_changes(&changes);
                if contact == BrushContact::Lifted {
                    self.finish_stroke();
                }
            }
        }
    }

    /// Ends the stroke being painted, if any, and saves it.
    pub(super) fn finish_stroke(&mut self) {
        if let Some(session) = &mut self.retouch
            && session.finish_stroke()
        {
            self.save_retouches();
        }
    }

    /// Undoes or redoes one stroke on the result being retouched.
    pub(super) fn step_retouch(&mut self, step: HistoryStep) {
        if let Some(session) = &mut self.retouch {
            let changes = session.step(step);
            if changes.is_empty() {
                return;
            }
            self.show_retouch_changes(&changes);
            self.save_retouches();
        }
    }

    /// Shows `changes` to the result being retouched in the viewer.
    fn show_retouch_changes(&mut self, changes: &[ChangedArea]) {
        let stack = self.selected_stack();
        let (Some(session), Some(stack)) = (&self.retouch, stack) else {
            return;
        };
        let (size, orientation) = session.layout();
        if let Some(shown) = self.results.shown_mut(stack) {
            shown.show_changes(changes, size, orientation);
        }
    }
}
