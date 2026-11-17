//! Deleting a stack's result, or moving its files to the Trash once the user confirms.

use std::path::PathBuf;
use std::time::Instant;

use anyhow::Context as _;
use eframe::egui;
use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

use super::StackerApp;
use crate::display_text::display_name;
use crate::selection::stack_index_after_removal;
use crate::stack_result::StoredResult;

/// Label of the confirmation dialog's button that deletes.
const CONFIRM_BUTTON: &str = "Move to Trash";

/// What the user answered in the confirmation dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Confirmation {
    Confirmed,
    Cancelled,
}

impl StackerApp {
    /// Deletes the result of the stack at `index`, from the cache too, so it doesn't
    /// come back when the folder reopens. The stack's frames stay.
    pub(super) fn remove_result(&mut self, index: usize) {
        let Some(result) = self.results.get(index) else {
            return;
        };
        let number = index + 1;
        // No confirmation: restacking brings the result back.
        if let StoredResult::Cached(key) = result.stored {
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
        self.show_notice(format!("Removed the result of Stack {number}"));
    }

    /// Asks the user to confirm, then moves the frames of the stack at `index` to the
    /// Trash and removes the stack from the library.
    pub(super) fn delete_stack(&mut self, index: usize, egui_ctx: &egui::Context) {
        let Some(folder) = &self.folder else {
            return;
        };
        let Some(paths) = folder.stack_paths(index) else {
            return;
        };
        let number = index + 1;
        if confirm(number, &paths) == Confirmation::Cancelled {
            return;
        }

        let started = Instant::now();
        // The Finder moves a stack's few dozen files in well under a second, and the
        // native dialog just blocked this frame anyway, so no background job is needed.
        let trashed = trash::delete_all(&paths)
            .with_context(|| format!("moving the frames of Stack {number} to the Trash"));
        if let Err(error) = trashed {
            // Some files may have moved before the failure, so rescan to match the disk.
            let path = folder.path.clone();
            self.open_folder(path, egui_ctx);
            self.show_error(&error);
            return;
        }
        tracing::info!(
            "Moved {} frames of Stack {number} to the Trash in {:.0?}",
            paths.len(),
            started.elapsed()
        );
        self.forget_stack(index, egui_ctx);
        self.show_notice(format!(
            "Moved Stack {number} ({} frames) to the Trash",
            paths.len()
        ));
    }

    /// Drops everything that refers to the stack at `index`, and moves the indices of
    /// the stacks after it up by one.
    fn forget_stack(&mut self, index: usize, egui_ctx: &egui::Context) {
        if let Some(folder) = &mut self.folder {
            folder.remove_stack(index, egui_ctx);
        }
        // Dropping a run on the removed stack cancels it.
        self.stack_run = self.stack_run.take().and_then(|mut run| {
            run.stack = stack_index_after_removal(run.stack, index)?;
            Some(run)
        });
        self.results.remove_stack(index);
        self.batch_after_stack_removed(index, egui_ctx);
    }
}

/// Shows a native dialog asking whether to move stack `number`'s files to the Trash.
fn confirm(number: usize, paths: &[PathBuf]) -> Confirmation {
    let (Some(first), Some(last)) = (paths.first(), paths.last()) else {
        return Confirmation::Cancelled;
    };
    let description = format!(
        "Its {} frames, {} to {}, will be moved to the Trash. \
         You can put them back from the Trash in Finder.",
        paths.len(),
        display_name(first),
        display_name(last),
    );
    let answer = MessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title(format!("Move Stack {number} to the Trash?"))
        .set_description(description)
        .set_buttons(MessageButtons::OkCancelCustom(
            CONFIRM_BUTTON.to_owned(),
            "Cancel".to_owned(),
        ))
        .show();
    match answer {
        MessageDialogResult::Custom(label) if label == CONFIRM_BUTTON => Confirmation::Confirmed,
        _ => Confirmation::Cancelled,
    }
}
