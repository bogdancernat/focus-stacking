//! Switching the viewer's mode from the keyboard.

use eframe::egui;
use egui::{Key, Modifiers};

use super::StackerApp;

impl StackerApp {
    /// Switches between Frame and Result on <kbd>Space</kbd>, and to the depth map
    /// and back on <kbd>D</kbd>, when the selected stack has a result. Runs before any
    /// panel, so a focused button never also takes Space as a click.
    pub(super) fn switch_view_on_keys(&mut self, ui: &egui::Ui) {
        let result = self.result_view();
        if result.is_none() {
            return;
        }
        let shown = self.view.shown_with(result);
        let (space, d) = ui.input_mut(|input| {
            (
                input.consume_key(Modifiers::NONE, Key::Space),
                input.consume_key(Modifiers::NONE, Key::D),
            )
        });
        if space {
            self.view = shown.after_space();
        } else if d {
            // The depth map exists once stacking finished; until then D does nothing.
            self.view = shown.after_d().shown_with(result);
        }
    }
}
