//! Renaming a stack in place: a text field over its title in the library, kept in
//! egui's memory from frame to frame while the user types.

use eframe::egui;
use egui::text::CCursorRange;
use egui::text_edit::TextEditOutput;
use egui::{Id, Key, Margin, Modifiers, Rect, TextEdit, TextStyle, UiBuilder, Vec2};

use crate::stack_moves::StackMoves;

/// Space between the field's text and its edge.
const FIELD_MARGIN: Margin = Margin::symmetric(4, 2);

/// The longest name, in characters: room for a description, short enough for a file name.
const MAX_NAME_LENGTH: usize = 80;

/// Whether the field has been given the keyboard yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
    /// Just started: focus the field and select its text.
    Wanted,
    /// The field has had the keyboard; losing it ends the rename.
    Taken,
}

/// A rename in progress.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackRename {
    /// Index of the stack being renamed.
    pub stack: usize,
    text: String,
    focus: Focus,
}

impl StackRename {
    /// The rename in progress, if any.
    pub fn current(egui_ctx: &egui::Context) -> Option<Self> {
        egui_ctx.data(|data| data.get_temp(memory_id()))
    }

    /// Starts renaming the stack at `stack`, whose `title` the field starts with, selected.
    pub fn start(egui_ctx: &egui::Context, stack: usize, title: &str) {
        let rename = Self {
            stack,
            text: title.to_owned(),
            focus: Focus::Wanted,
        };
        egui_ctx.data_mut(|data| data.insert_temp(memory_id(), rename));
    }

    /// Keeps the rename in progress, if any, with its stack through a rescan of the
    /// folder. Ends it if that stack is gone.
    pub fn follow_moves(egui_ctx: &egui::Context, moves: &StackMoves) {
        let Some(mut rename) = Self::current(egui_ctx) else {
            return;
        };
        egui_ctx.data_mut(|data| match moves.new_index(rename.stack) {
            Some(stack) => {
                rename.stack = stack;
                data.insert_temp(memory_id(), rename);
            }
            None => {
                data.remove::<Self>(memory_id());
            }
        });
    }

    /// Shows the field over `title`, the rect of the entry's title line. Returns the
    /// new name once the user confirms it, with Enter or by clicking elsewhere.
    /// Escape cancels.
    pub fn show(mut self, ui: &mut egui::Ui, title: Rect) -> Option<String> {
        let margin = Vec2::new(f32::from(FIELD_MARGIN.left), f32::from(FIELD_MARGIN.top));
        let rect = title.expand2(margin);
        // Not allocated in `ui`, since the entry under it has already taken the space.
        let mut field_ui = ui.new_child(UiBuilder::new().max_rect(rect));
        let TextEditOutput {
            response, state, ..
        } = TextEdit::singleline(&mut self.text)
            .font(TextStyle::Body)
            .margin(FIELD_MARGIN)
            .char_limit(MAX_NAME_LENGTH)
            .desired_width(rect.width())
            .show(&mut field_ui);

        match self.focus {
            Focus::Wanted => {
                response.request_focus();
                let mut state = state;
                let all = CCursorRange::select_all_str(&self.text);
                state.cursor.set_char_range(Some(all));
                state.store(ui.ctx(), response.id);
                self.focus = Focus::Taken;
            }
            Focus::Taken if !response.has_focus() => return self.finish(ui),
            Focus::Taken => {}
        }
        ui.ctx()
            .data_mut(|data| data.insert_temp(memory_id(), self));
        None
    }

    /// Ends the rename now that the field has lost the keyboard. Returns the new name,
    /// unless the user pressed Escape.
    fn finish(self, ui: &egui::Ui) -> Option<String> {
        ui.ctx().data_mut(|data| data.remove::<Self>(memory_id()));
        // Taken, so they don't also cancel a running stack or reach other shortcuts.
        let (escaped, _) = ui.input_mut(|input| {
            (
                input.consume_key(Modifiers::NONE, Key::Escape),
                input.consume_key(Modifiers::NONE, Key::Enter),
            )
        });
        (!escaped).then_some(self.text)
    }
}

/// Where the rename in progress is kept in egui's memory.
fn memory_id() -> Id {
    Id::unique("stack_rename")
}
