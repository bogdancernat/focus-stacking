//! Deleting a stack's result, or moving a stack's files to the Trash once the user
//! confirms.

use std::path::PathBuf;
use std::time::Instant;

use anyhow::Context as _;
use eframe::egui;
use egui::{Key, Modifiers};

use super::StackerApp;
use crate::confirmation::Confirmation;
use crate::display_text::display_name;
use crate::selected_entries::SelectedEntries;
use crate::stack_result::StoredResult;
use crate::trash_files;
use crate::view_mode::ViewerLayout;

impl StackerApp {
    /// Deletes the result of the stack at `index`, from the cache too, so it doesn't
    /// come back when the folder reopens. The stack's frames stay.
    pub(super) fn remove_result(&mut self, index: usize) {
        let Some(result) = self.results.get(index) else {
            return;
        };
        let number = index + 1;
        let stored = result.stored.clone();
        // Restacking brings a result back, but not its retouches.
        if self.confirm_losing_retouches(&[index], "Remove Result") == Confirmation::Cancelled {
            return;
        }
        if let StoredResult::Cached(key) = stored {
            // Its retouches go too, so there is nothing to save or show again.
            self.retouch.take_if(|session| session.key == key);
            let removed = self
                .cache
                .remove(key)
                .with_context(|| format!("removing the result of Stack {number}"));
            if let Err(error) = removed {
                self.show_error(&error);
                return;
            }
        }
        self.results.remove(index);
        self.mark_export_stale(index);
        self.forget_result_thumbnail(index);
        self.show_notice(format!("Removed the result of Stack {number}"));
    }

    /// Deletes what the viewer shows on <kbd>Delete</kbd>, once the user confirms.
    pub(super) fn delete_on_key(&mut self, ui: &egui::Ui) {
        // While a stack is being renamed, Delete edits its name. The grid shows no pile.
        if ui.ctx().text_edit_focused() || self.layout == ViewerLayout::Grid {
            return;
        }
        // egui calls a Mac's Delete key Backspace, and Fn+Delete Delete.
        let pressed = ui.input_mut(|input| {
            input.consume_key(Modifiers::NONE, Key::Backspace)
                || input.consume_key(Modifiers::NONE, Key::Delete)
        });
        if pressed {
            self.delete_selected(ui.ctx());
        }
    }

    /// Deletes the selected single images, or the selected stacks or frames if there are
    /// several, once the user confirms. A single stack or frame is deleted only from its
    /// menu: with both selected, it would be unclear which one goes.
    pub(super) fn delete_selected(&mut self, egui_ctx: &egui::Context) {
        let Some(folder) = &self.folder else {
            return;
        };
        if folder.shown_single().is_some() {
            let selected = folder.selected_singles.clone();
            self.delete_singles(&selected, egui_ctx);
        } else if folder.selected_stacks.is_several() {
            let selected = folder.selected_stacks.clone();
            self.delete_stacks(&selected, egui_ctx);
        } else if self.retouch.is_none()
            && folder.selected_frames.is_several()
            && let Some(stack) = self.selected_stack()
        {
            // While retouching, the filmstrip doesn't show which frames are selected.
            let selected = folder.selected_frames.clone();
            self.delete_frames(stack, &selected, egui_ctx);
        }
    }

    /// Asks the user to confirm, then moves the frames of the stacks at `indices` to the
    /// Trash and removes the stacks from the library.
    pub(super) fn delete_stacks(&mut self, indices: &SelectedEntries, egui_ctx: &egui::Context) {
        let Some(folder) = &self.folder else {
            return;
        };
        let paths: Vec<PathBuf> = indices
            .iter()
            .filter_map(|index| folder.stack_paths(index))
            .flatten()
            .collect();
        let mut numbers = indices.iter().map(|index| index + 1);
        let what = match (numbers.next(), numbers.next()) {
            (None, _) => return,
            (Some(number), None) => format!("Stack {number}"),
            _ => format!("{} stacks", indices.len()),
        };
        let title = format!("Move {what} to the Trash?");
        let description = frames_description(indices, &paths);
        if trash_files::confirm_trash(&title, &description, &paths) == Confirmation::Cancelled {
            return;
        }

        let started = Instant::now();
        // The Finder moves a stack's few dozen files in well under a second, and the
        // native dialog just blocked this frame anyway, so no background job is needed.
        let trashed = trash_files::move_to_trash(&paths)
            .with_context(|| format!("moving the frames of {what} to the Trash"));
        if let Err(error) = trashed {
            // Any that did move leave the library when the folder is scanned again.
            self.show_error(&error);
            return;
        }
        tracing::info!(
            "Moved {} frames of {what} to the Trash in {:.0?}",
            paths.len(),
            started.elapsed()
        );
        self.forget_stacks(indices, egui_ctx);
        self.show_notice(format!(
            "Moved {what} ({} frames) to the Trash",
            paths.len()
        ));
    }

    /// Drops everything that refers to the stacks at `indices`, and moves what refers to
    /// the others to their new indices.
    fn forget_stacks(&mut self, indices: &SelectedEntries, egui_ctx: &egui::Context) {
        let shown_before = self.selected_stack();
        let moves = self
            .folder
            .as_mut()
            .and_then(|folder| folder.remove_stacks(indices, egui_ctx));
        if let Some(moves) = moves {
            self.follow_moves(&moves, egui_ctx);
            // Another stack may be shown at the same index.
            self.start_view_if_stack_changed(shown_before.and_then(|stack| moves.new_index(stack)));
        }
    }
}

/// What the confirmation dialog says about the frames at `paths` of the stacks at
/// `indices`.
fn frames_description(indices: &SelectedEntries, paths: &[PathBuf]) -> String {
    let count = paths.len();
    let frames = match (paths, indices.is_several()) {
        ([first, .., last], false) => format!(
            "Its {count} frames, {} to {},",
            display_name(first),
            display_name(last)
        ),
        _ => format!("Their {count} frames"),
    };
    format!("{frames} will be moved to the Trash. You can put them back from the Trash in Finder.")
}
