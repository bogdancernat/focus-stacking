//! The pile of prints that stands for several selected stacks or single images.

use std::path::Path;

use eframe::egui;
use stack_core::CacheKey;

use super::{FolderContents, OpenedFolder};
use crate::scanned_folder::ScannedFolder;
use crate::selected_entries::SelectedEntries;
use crate::selection::Selection;

impl OpenedFolder {
    /// Whether several entries are selected, so the viewer shows their pile instead of
    /// one of them.
    pub fn shows_pile(&self) -> bool {
        self.selected_stacks.is_several() || self.selected_singles.is_several()
    }

    /// The key of the selected stack that the print of `path` stands for, or `None` for
    /// a single image's print.
    pub fn pile_stack_key(&self, path: &Path) -> Option<CacheKey> {
        let scanned = self.scanned()?;
        let stack = self
            .selected_stacks
            .iter()
            .find(|&stack| first_file(scanned, stack) == Some(path))?;
        scanned.key(stack)
    }

    /// Keeps the pile of prints and their images in step with the selected entries.
    /// The pile is empty unless several are selected. Call once per frame.
    pub(super) fn follow_pile(&mut self, egui_ctx: &egui::Context) {
        // Matched on the field, not through `scanned()`, so `pile` can be borrowed too.
        let entries = match (&self.contents, self.selection) {
            (FolderContents::Scanned(scanned), Some(shown)) => pile_entries(
                scanned,
                shown,
                &self.selected_stacks,
                &self.selected_singles,
            ),
            _ => None,
        };
        match entries {
            Some((selected, shown)) => {
                let now = egui_ctx.input(|input| input.time);
                self.pile.follow(&selected, shown, now);
            }
            None => self.pile.clear(),
        }
        let prints = self.pile.prints();
        self.pile_images
            .keep_only(|path| prints.iter().any(|print| print.path == path));
        self.pile_images
            .request(prints.iter().map(|print| print.path.as_path()), egui_ctx);
    }

    /// Loads the results on the pile's prints, for the stacks that `has_result` says
    /// have one, and lets go of the others. Call once per frame.
    pub fn follow_pile_results(
        &mut self,
        has_result: impl Fn(usize) -> bool,
        egui_ctx: &egui::Context,
    ) {
        let FolderContents::Scanned(scanned) = &self.contents else {
            return;
        };
        let keys: Vec<CacheKey> = self
            .selected_stacks
            .iter()
            .filter(|&stack| has_result(stack))
            .filter(|&stack| {
                first_file(scanned, stack).is_some_and(|path| self.pile.contains(path))
            })
            .filter_map(|stack| scanned.key(stack))
            .collect();
        self.pile_results.keep_only(&keys);
        self.pile_results.request(keys, egui_ctx);
    }
}

/// The files that stand for the selected entries, a stack's first frame or the single
/// image itself, and which of them stands for the `shown` one. `None` unless several
/// are selected.
fn pile_entries<'a>(
    scanned: &'a ScannedFolder,
    shown: Selection,
    stacks: &SelectedEntries,
    singles: &SelectedEntries,
) -> Option<(Vec<&'a Path>, &'a Path)> {
    match shown {
        Selection::StackFrame { stack, .. } if stacks.is_several() => {
            let files = stacks.iter().filter_map(|stack| first_file(scanned, stack));
            Some((files.collect(), first_file(scanned, stack)?))
        }
        Selection::Single(index) if singles.is_several() => {
            let file = |index: usize| Some(scanned.groups.singles.get(index)?.path.as_path());
            Some((singles.iter().filter_map(file).collect(), file(index)?))
        }
        _ => None,
    }
}

/// The first frame's file of the stack at `stack`.
fn first_file(scanned: &ScannedFolder, stack: usize) -> Option<&Path> {
    let frame = scanned.groups.stacks.get(stack)?.frames.first()?;
    Some(&frame.path)
}
