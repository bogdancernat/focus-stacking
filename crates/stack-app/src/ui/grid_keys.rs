//! Walking the viewer's grid from the keyboard: the arrows move the shown stack in
//! reading order, and <kbd>Return</kbd> opens it.

use eframe::egui;
use egui::{Key, Modifiers};

/// A key that acts on the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridKey {
    Left,
    Right,
    Up,
    Down,
    /// <kbd>Return</kbd>: open the shown stack in the viewer.
    Open,
}

impl GridKey {
    /// The grid's key pressed this frame, if any, consumed so nothing else acts on it.
    /// While a stack is being renamed, keys go to its name instead.
    pub fn pressed(ui: &egui::Ui) -> Option<Self> {
        if ui.ctx().text_edit_focused() {
            return None;
        }
        let keys = [
            (Key::ArrowLeft, Self::Left),
            (Key::ArrowRight, Self::Right),
            (Key::ArrowUp, Self::Up),
            (Key::ArrowDown, Self::Down),
            (Key::Enter, Self::Open),
        ];
        ui.input_mut(|input| {
            keys.into_iter()
                .find(|&(key, _)| input.consume_key(Modifiers::NONE, key))
                .map(|(_, grid_key)| grid_key)
        })
    }

    /// Where this key moves from the tile at `position`, of `count` tiles laid out
    /// `columns` to a row. Left and right go through reading order, so they wrap at
    /// row ends. Up and down move a row; down from above a short last row lands on its
    /// last tile. At an edge, and for Open, it stays put.
    pub fn step(self, position: usize, count: usize, columns: usize) -> usize {
        let columns = columns.max(1);
        let last = count.saturating_sub(1);
        match self {
            Self::Left => position.saturating_sub(1),
            Self::Right => (position + 1).min(last),
            Self::Up => position.checked_sub(columns).unwrap_or(position),
            Self::Down if position / columns < last / columns => (position + columns).min(last),
            Self::Down | Self::Open => position,
        }
    }
}
