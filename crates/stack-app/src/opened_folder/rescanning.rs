//! Keeping the opened folder in step with its files on disk.

use std::collections::HashMap;
use std::mem;
use std::path::Path;

use eframe::egui;

use super::{FolderContents, OpenedFolder};
use crate::background_job::BackgroundJob;
use crate::folder_watch;
use crate::frame_preview::FramePreview;
use crate::scanned_folder::ScannedFolder;
use crate::selected_entries::SelectedEntries;
use crate::selection::Selection;
use crate::stack_moves::StackMoves;

impl OpenedFolder {
    /// Shows the folder's files as they are now, if they changed, and keeps watching
    /// them. Returns where the stacks went after a change. Call once per frame.
    pub fn poll_changes(&mut self, egui_ctx: &egui::Context) -> Option<StackMoves> {
        let moves = self
            .finished_rescan()
            .and_then(|rescanned| self.apply_rescan(rescanned, egui_ctx));
        // In the same frame, since nothing may cause another one for a while.
        self.keep_watching(egui_ctx);
        moves
    }

    /// Scans the folder again without waiting for a change to be noticed, e.g. after some
    /// of its files were moved to the Trash. [`Self::poll_changes`] picks up the scan.
    pub fn rescan_now(&mut self, egui_ctx: &egui::Context) -> anyhow::Result<()> {
        // A rescan under way may still list the files, and would bring them back.
        self.watch = None;
        let folder = self.path.clone();
        let cache = self.cache.clone();
        let rescan = BackgroundJob::spawn("folder-rescan", egui_ctx, move |job| {
            ScannedFolder::scan(&folder, &cache, job)
        })?;
        self.watch = Some(rescan);
        Ok(())
    }

    /// The new scan, once the folder has changed and been scanned again.
    fn finished_rescan(&mut self) -> Option<ScannedFolder> {
        let outcome = self.watch.as_mut()?.poll()?;
        self.watch = None;
        match outcome {
            Ok(rescanned) => Some(rescanned),
            Err(error) => {
                // The folder may have gone in the middle of the scan. Watching goes on.
                tracing::warn!("Cannot scan {} again: {error:#}", self.path.display());
                None
            }
        }
    }

    /// Starts watching the folder, once it is scanned, unless it is watched already.
    fn keep_watching(&mut self, egui_ctx: &egui::Context) {
        let FolderContents::Scanned(scanned) = &self.contents else {
            return;
        };
        if self.watch.is_some() {
            return;
        }
        let watch = folder_watch::rescan_on_change(
            self.path.clone(),
            scanned.files.clone(),
            self.cache.clone(),
            egui_ctx,
        );
        match watch {
            Ok(watch) => self.watch = Some(watch),
            Err(error) => tracing::warn!("Cannot watch {}: {error:#}", self.path.display()),
        }
    }

    /// Replaces the folder's contents with `rescanned`, keeping the selection.
    fn apply_rescan(
        &mut self,
        mut rescanned: ScannedFolder,
        egui_ctx: &egui::Context,
    ) -> Option<StackMoves> {
        let FolderContents::Scanned(scanned) = &mut self.contents else {
            return None;
        };
        let moves = rescanned.carry_over(scanned);
        let earlier = mem::replace(scanned, rescanned);

        let outdated = earlier.files.outdated_in(&scanned.files);
        self.thumbnails.forget(&outdated);
        self.pile_images.forget(&outdated);
        self.thumbnails
            .request(scanned.library_entry_paths(), egui_ctx);
        let shown_file = self.preview.shown().map(|(path, _)| path);
        if shown_file.is_some_and(|shown| outdated.iter().any(|path| path == shown)) {
            self.preview = FramePreview::new();
        }
        self.select_again(&earlier, egui_ctx);
        Some(moves)
    }

    /// Selects the files that were selected in `earlier` where they are now. If the
    /// shown file is gone, shows what is closest to it.
    fn select_again(&mut self, earlier: &ScannedFolder, egui_ctx: &egui::Context) {
        let Some(scanned) = self.scanned() else {
            return;
        };
        let places = scanned.places();
        // A stack is followed by its first file that is still in one.
        let stack_now = |stack: usize| {
            let frames = &earlier.groups.stacks.get(stack)?.frames;
            frames
                .iter()
                .find_map(|frame| match places.get(frame.path.as_path())? {
                    Selection::StackFrame { stack, .. } => Some(*stack),
                    Selection::Single(_) => None,
                })
        };
        let mut selected: SelectedEntries =
            self.selected_stacks.iter().filter_map(stack_now).collect();
        let mut selected_singles: SelectedEntries = self
            .selected_singles
            .iter()
            .filter_map(|index| earlier.groups.singles.get(index))
            .filter_map(|frame| match places.get(frame.path.as_path())? {
                Selection::Single(index) => Some(*index),
                Selection::StackFrame { .. } => None,
            })
            .collect();
        let shown_stack = self.shown_stack().and_then(stack_now);
        let shown = self
            .selection
            .and_then(|selection| earlier.frame(selection))
            .and_then(|frame| places.get(frame.path.as_path()).copied())
            .or_else(|| {
                let stack = shown_stack.or_else(|| selected.iter().next())?;
                Some(Selection::StackFrame { stack, frame: 0 })
            })
            .or_else(|| selected_singles.iter().next().map(Selection::Single))
            .or_else(|| closest_entry(self.selection, scanned));

        let Some(shown) = shown else {
            self.selection = None;
            self.selected_stacks = SelectedEntries::default();
            self.selected_singles = SelectedEntries::default();
            self.preview = FramePreview::new();
            return;
        };
        let selected_frames = self.frames_now(earlier, shown, &places);
        match shown {
            Selection::StackFrame { stack, .. } => {
                selected.insert(stack);
                selected_singles = SelectedEntries::default();
            }
            Selection::Single(index) => {
                selected_singles.insert(index);
                selected = SelectedEntries::default();
            }
        }
        self.selected_stacks = selected;
        self.selected_singles = selected_singles;
        self.show(shown, egui_ctx);
        // Showing the frame selected only that one.
        if let Selection::StackFrame { frame, .. } = shown
            && selected_frames.contains(frame)
        {
            self.selected_frames = selected_frames;
        }
    }

    /// Where the frames that were selected in `earlier` are now in the stack of `shown`,
    /// given the `places` of all files.
    fn frames_now(
        &self,
        earlier: &ScannedFolder,
        shown: Selection,
        places: &HashMap<&Path, Selection>,
    ) -> SelectedEntries {
        let (Some(stack_before), Selection::StackFrame { stack: now, .. }) =
            (self.shown_stack(), shown)
        else {
            return SelectedEntries::default();
        };
        self.selected_frames
            .iter()
            .filter_map(|frame| {
                earlier.frame(Selection::StackFrame {
                    stack: stack_before,
                    frame,
                })
            })
            .filter_map(|file| match places.get(file.path.as_path())? {
                Selection::StackFrame { stack, frame } if *stack == now => Some(*frame),
                _ => None,
            })
            .collect()
    }
}

/// The entry of `scanned` that took the place of `gone`, or its first stack if nothing
/// was shown. `None` if there is no such entry.
fn closest_entry(gone: Option<Selection>, scanned: &ScannedFolder) -> Option<Selection> {
    let last_stack = scanned.groups.stacks.len().checked_sub(1);
    let last_single = scanned.groups.singles.len().checked_sub(1);
    let first_frame = |stack| Selection::StackFrame { stack, frame: 0 };
    match gone {
        Some(Selection::StackFrame { stack, .. }) => {
            last_stack.map(|last| first_frame(stack.min(last)))
        }
        Some(Selection::Single(index)) => {
            last_single.map(|last| Selection::Single(index.min(last)))
        }
        None => last_stack.map(|_| first_frame(0)),
    }
}
