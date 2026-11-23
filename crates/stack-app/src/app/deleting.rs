//! Deleting a stack's result, or moving a stack's or a single image's files to the
//! Trash once the user confirms.

use std::path::PathBuf;
use std::time::Instant;

use anyhow::Context as _;
use eframe::egui;
use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

use super::StackerApp;
use crate::display_text::display_name;
use crate::selection::index_after_removal;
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
        self.mark_export_stale(index);
        self.forget_result_thumbnail(index);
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
        let title = format!("Move Stack {number} to the Trash?");
        if confirm(&title, &stack_description(&paths)) == Confirmation::Cancelled {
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
        let deleted_shown_stack = self.selected_stack() == Some(index);
        self.forget_stack(index, egui_ctx);
        // The next stack moved into its place, so the shown index alone doesn't change.
        if deleted_shown_stack {
            self.start_view_on_shown_stack();
        }
        self.show_notice(format!(
            "Moved Stack {number} ({} frames) to the Trash",
            paths.len()
        ));
    }

    /// Asks the user to confirm, then moves the single image at `index` to the Trash
    /// and removes it from the library.
    pub(super) fn delete_single(&mut self, index: usize, egui_ctx: &egui::Context) {
        let Some(path) = self
            .folder
            .as_ref()
            .and_then(|folder| folder.single_path(index))
        else {
            return;
        };
        let name = display_name(&path).into_owned();
        let title = format!("Move {name} to the Trash?");
        let description = "You can put it back from the Trash in Finder.";
        if confirm(&title, description) == Confirmation::Cancelled {
            return;
        }
        let trashed = trash::delete(&path).with_context(|| format!("moving {name} to the Trash"));
        if let Err(error) = trashed {
            self.show_error(&error);
            return;
        }
        tracing::info!("Moved single image {name} to the Trash");
        if let Some(folder) = &mut self.folder {
            folder.remove_single(index, egui_ctx);
        }
        self.show_notice(format!("Moved {name} to the Trash"));
    }

    /// Drops everything that refers to the stack at `index`, and moves the indices of
    /// the stacks after it up by one.
    fn forget_stack(&mut self, index: usize, egui_ctx: &egui::Context) {
        if let Some(folder) = &mut self.folder {
            folder.remove_stack(index, egui_ctx);
        }
        // Dropping a run on the removed stack cancels it.
        self.stack_run = self.stack_run.take().and_then(|mut run| {
            run.stack = index_after_removal(run.stack, index)?;
            Some(run)
        });
        self.results.remove_stack(index);
        self.batch_after_stack_removed(index, egui_ctx);
    }
}

/// What the confirmation dialog says about a stack's frames at `paths`.
fn stack_description(paths: &[PathBuf]) -> String {
    let (Some(first), Some(last)) = (paths.first(), paths.last()) else {
        return String::new();
    };
    format!(
        "Its {} frames, {} to {}, will be moved to the Trash. \
         You can put them back from the Trash in Finder.",
        paths.len(),
        display_name(first),
        display_name(last),
    )
}

/// Shows a native dialog with `title` and `description`, asking whether to move files
/// to the Trash.
fn confirm(title: &str, description: &str) -> Confirmation {
    let answer = MessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title(title)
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
