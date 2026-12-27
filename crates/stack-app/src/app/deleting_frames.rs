//! Moving some of the shown stack's frames to the Trash once the user confirms.

use std::path::PathBuf;

use anyhow::Context as _;
use eframe::egui;
use stack_core::{CacheKey, FocusStack, FrameGroups};

use super::StackerApp;
use super::deleting_singles::files_description;
use crate::confirmation::Confirmation;
use crate::display_text::{display_name, error_message};
use crate::excluded_frames;
use crate::selected_entries::SelectedEntries;
use crate::stack_moves::StackMoves;
use crate::stack_result::StoredResult;
use crate::trash_files;

impl StackerApp {
    /// Asks the user to confirm, then moves `frames` of the stack at `stack`, the shown
    /// one, to the Trash. Deletes the whole stack if those are all its frames.
    pub(super) fn delete_frames(
        &mut self,
        stack: usize,
        frames: &SelectedEntries,
        egui_ctx: &egui::Context,
    ) {
        let scanned = self.folder.as_ref().and_then(|folder| folder.scanned());
        let Some(all) = scanned.and_then(|scanned| scanned.groups.stacks.get(stack)) else {
            return;
        };
        let remaining: SelectedEntries = (0..all.frames.len())
            .filter(|&frame| !frames.contains(frame))
            .collect();
        if remaining.len() == 0 {
            self.delete_stacks(&SelectedEntries::only(stack), egui_ctx);
            return;
        }
        let paths: Vec<PathBuf> = frames
            .iter()
            .filter_map(|frame| Some(all.frames.get(frame)?.path.clone()))
            .collect();
        let what = match paths.as_slice() {
            [] => return,
            [path] => display_name(path).into_owned(),
            _ => format!("{} frames", paths.len()),
        };
        let indices: Vec<usize> = remaining.iter().collect();
        let left = stack_core::group_frames(excluded_frames::subset(all, &indices).frames);

        let consequences = [self.result_loss(stack), regrouping(&left)];
        let mut description = files_description(&paths);
        for consequence in consequences.into_iter().flatten() {
            description.push_str("\n\n");
            description.push_str(&consequence);
        }
        let title = format!("Move {what} of Stack {} to the Trash?", stack + 1);
        if trash_files::confirm_trash(&title, &description, &paths) == Confirmation::Cancelled {
            return;
        }
        let trashed = trash_files::move_to_trash(&paths)
            .with_context(|| format!("moving {what} to the Trash"));
        if let Err(error) = trashed {
            // Any that did move leave the library when the folder is scanned again.
            self.show_error(&error);
            return;
        }
        tracing::info!("Moved {what} of Stack {} to the Trash", stack + 1);
        self.keep_name(stack, left.stacks.first());
        self.follow_deleted_frames(stack, &remaining, egui_ctx);
        self.show_notice(format!("Moved {what} to the Trash"));
    }

    /// What the confirmation says about the result of the stack at `stack`, if it has
    /// one: a result belongs to the exact files of its stack.
    fn result_loss(&self, stack: usize) -> Option<String> {
        let result = self.results.get(stack)?;
        let retouched = matches!(
            result.stored,
            StoredResult::Cached(key) if self.cache.is_retouched(key)
        );
        let lost = if retouched {
            "its result and the retouches on it"
        } else {
            "its result"
        };
        Some(format!(
            "The stack loses {lost}, and needs stacking again. To avoid that, exclude the \
             frames instead."
        ))
    }

    /// Gives the name of the stack at `stack` to `left`, what is left of it. Names go
    /// by a stack's files, so it would lose it otherwise.
    fn keep_name(&mut self, stack: usize, left: Option<&FocusStack>) {
        let (Some(name), Some(left)) = (self.stack_name(stack).map(str::to_owned), left) else {
            return;
        };
        match CacheKey::of_stack(left) {
            Ok(key) => self.stack_names.set(key, &name),
            Err(error) => {
                let message = error_message(&error);
                tracing::warn!("Cannot keep the name \"{name}\": {message}");
            }
        }
    }

    /// Drops what belonged to the stack at `stack` with all its frames, shows one of the
    /// `remaining` ones, and scans the folder again.
    fn follow_deleted_frames(
        &mut self,
        stack: usize,
        remaining: &SelectedEntries,
        egui_ctx: &egui::Context,
    ) {
        let Some(folder) = &mut self.folder else {
            return;
        };
        if let Some((_, shown)) = folder.selected_stack()
            && let Some(nearest) = remaining.nearest(shown)
        {
            folder.select_frame(nearest, egui_ctx);
        }
        let stack_count = folder
            .scanned()
            .map_or(0, |scanned| scanned.groups.stacks.len());
        let rescan = folder.rescan_now(egui_ctx);
        self.follow_moves(&StackMoves::after_change(stack_count, stack), egui_ctx);
        if let Err(error) = rescan {
            self.show_error(&error);
        }
    }
}

/// What the confirmation says about the frames `left`, if they no longer make one
/// stack: a gap in its shots that took too long ends it.
fn regrouping(left: &FrameGroups) -> Option<String> {
    match (left.stacks.len(), left.singles.len()) {
        (1, 0) => None,
        (0, 1) => Some("The one frame left becomes a single image.".to_owned()),
        (stacks, singles) => Some(format!(
            "This leaves too long a gap in the stack, which splits it into {}. To keep it whole, \
             exclude the frames instead.",
            parts(stacks, singles)
        )),
    }
}

/// "2 stacks and 1 single image", leaving out what there is none of.
fn parts(stacks: usize, singles: usize) -> String {
    let counted = |count: usize, noun: &str| match count {
        0 => None,
        1 => Some(format!("1 {noun}")),
        _ => Some(format!("{count} {noun}s")),
    };
    let parts = [counted(stacks, "stack"), counted(singles, "single image")];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    parts.join(" and ")
}
