//! Keeping the library's result thumbnails in step with the results.

use eframe::egui;

use super::StackerApp;
use crate::opened_folder::FolderContents;

impl StackerApp {
    /// Loads the thumbnails of the shown folder's results for the library, and lends
    /// the shown result's own to its stack while that has none. Loads larger ones for
    /// the pile of several selected stacks. Call once per frame,
    /// after the shown result follows the selection.
    pub(super) fn follow_result_thumbnails(&mut self, egui_ctx: &egui::Context) {
        let selected = self.selected_stack();
        let Some(folder) = &mut self.folder else {
            return;
        };
        let FolderContents::Scanned(scanned) = &folder.contents else {
            return;
        };
        let stacked = (0..scanned.groups.stacks.len())
            .filter(|&stack| self.results.get(stack).is_some())
            .filter_map(|stack| scanned.key(stack));
        folder.result_thumbnails.request(stacked, egui_ctx);
        let shown =
            selected.and_then(|stack| Some((scanned.key(stack)?, self.results.shown(stack)?)));
        if let Some((key, shown)) = shown {
            folder.result_thumbnails.lend(key, &shown.image.thumbnail);
        }
        folder.follow_pile_results(|stack| self.results.get(stack).is_some(), egui_ctx);
    }

    /// Forgets the library thumbnail of the result of the stack at `stack`, which
    /// changed or went.
    pub(super) fn forget_result_thumbnail(&mut self, stack: usize) {
        let key = self.stack_key(stack);
        if let (Some(key), Some(folder)) = (key, &mut self.folder) {
            folder.forget_result_thumbnails(key);
        }
    }
}
