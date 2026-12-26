//! The viewer toolbar's Retouch button, which starts and stops retouching the shown
//! result. Also flipped by pressing <kbd>R</kbd>.

use eframe::egui;
use egui::{Key, Modifiers};
use egui_phosphor::regular as icons;

use crate::result_view::ResultView;
use crate::ui::retouch_bar::RetouchAction;
use crate::ui::widgets::{self, ToggleState};
use crate::view_mode::ViewMode;

/// Whether the shown result is being retouched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetouchToggle {
    Off,
    On,
}

impl RetouchToggle {
    /// The state for the viewer in mode `shown`, or `None` unless it shows a finished
    /// `result`.
    pub fn of(shown: ViewMode, result: Option<ResultView<'_>>) -> Option<Self> {
        match (shown, result) {
            (ViewMode::Result, Some(ResultView::Final { retouch, .. })) => {
                Some(retouch.map_or(Self::Off, |_| Self::On))
            }
            _ => None,
        }
    }
}

/// The button that starts and stops retouching, lit meanwhile, and its key.
pub fn show(ui: &mut egui::Ui, toggle: RetouchToggle) -> Option<RetouchAction> {
    let state = match toggle {
        RetouchToggle::On => ToggleState::On,
        RetouchToggle::Off => ToggleState::Off,
    };
    let button = widgets::toggle_button(ui, icons::PAINT_BRUSH, Some("Retouch"), state);
    let clicked = ui
        .add(button)
        .on_hover_text("Copy spots from single frames onto the result (R)")
        .clicked();
    let typing = ui.ctx().text_edit_focused();
    let pressed = !typing && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::R));
    (clicked || pressed).then_some(match toggle {
        RetouchToggle::Off => RetouchAction::Start,
        RetouchToggle::On => RetouchAction::Done,
    })
}
