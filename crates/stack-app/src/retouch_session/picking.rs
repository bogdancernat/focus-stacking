//! Picking the frame a retouch copies from.

use eframe::egui::Pos2;
use stack_core::StrokePoint;

use super::RetouchSession;

impl RetouchSession {
    /// Copies from the frame sharpest at `point`, in texture coordinates. Does nothing
    /// outside the image.
    pub fn pick_sharpest_at(&mut self, point: Pos2) {
        let Some(loaded) = &self.loaded else {
            return;
        };
        let StrokePoint { x, y } = self.stored_point(point);
        if let Some(index) = loaded.depth.sharpest_at(x, y) {
            self.source.pick(index);
        }
    }

    /// Copies from the frame at `frame` of the stack or, if that wasn't stacked, from
    /// the next one that was, going the same way from the current one.
    pub fn pick_frame(&mut self, frame: usize) {
        let forward = self.source_frame().is_none_or(|current| frame >= current);
        let found = if forward {
            self.stacked_frames.iter().position(|&index| index >= frame)
        } else {
            self.stacked_frames
                .iter()
                .rposition(|&index| index <= frame)
        };
        if let Some(index) = found {
            self.source.pick(index);
        }
    }
}
