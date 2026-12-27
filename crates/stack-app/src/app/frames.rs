//! The filmstrip: what it shows of the selected stack, and acting on its clicks.

use eframe::egui;

use super::StackerApp;
use crate::excluded_frames::FrameUse;
use crate::frame_contributions::Contributions;
use crate::retouch_session::RetouchSession;
use crate::selected_entries::SelectedEntries;
use crate::ui::filmstrip::{FilmstripAction, Strip};
use crate::view_mode::ViewMode;

impl StackerApp {
    /// The selected stack's frames for the filmstrip, if one stack is selected.
    pub(super) fn filmstrip(&self) -> Option<Strip<'_>> {
        // The pile stands for several stacks, so one's frames would mislead.
        if self.shows_pile() {
            return None;
        }
        let index = self.selected_stack()?;
        let folder = self.folder.as_ref()?;
        let (stack, shown_frame) = folder.selected_stack()?;
        let result = self.result_view();
        // While retouching, the frames are what to copy from, so that one is outlined.
        let source = self.retouch.as_ref().and_then(RetouchSession::source_frame);
        let (shown_frame, shown) = match source {
            Some(source) => (source, ViewMode::Frame),
            None => (shown_frame, self.view.shown_with(result)),
        };
        let selected = match source {
            Some(source) => SelectedEntries::only(source),
            // A few indices, so cloning them each frame is cheap.
            None => folder.selected_frames.clone(),
        };
        Some(Strip {
            stack,
            selected,
            shown_frame,
            shown,
            result,
            excluded: folder.scanned()?.excluded(index)?,
            contributions: self.contributions(),
            thumbnails: &folder.thumbnails,
        })
    }

    /// How much each frame of the selected stack added to its result, once the
    /// result is loaded.
    fn contributions(&self) -> Option<Contributions<'_>> {
        let stack = self.selected_stack()?;
        // While the stack is restacked, its old result's shares would mislead.
        if self
            .stack_run
            .as_ref()
            .is_some_and(|run| run.stack == stack)
        {
            return None;
        }
        let result = self.results.get(stack)?;
        let shown = self.results.shown(stack)?;
        Some(Contributions::new(&result.stacked_frames, &shown.shares))
    }

    /// The selected stack's frames that its result barely used and that are still
    /// included, by index into its frames.
    pub(super) fn unused_included_frames(&self) -> Vec<usize> {
        let (Some(stack), Some(contributions)) = (self.selected_stack(), self.contributions())
        else {
            return Vec::new();
        };
        let Some(excluded) = self
            .folder
            .as_ref()
            .and_then(|folder| folder.scanned()?.excluded(stack))
        else {
            return Vec::new();
        };
        contributions
            .unused_frames()
            .into_iter()
            .filter(|&frame| excluded.frame_use(frame) == FrameUse::Included)
            .collect()
    }

    /// Leaves out the selected stack's frames that its result barely used.
    pub(super) fn exclude_unused_frames(&mut self) {
        let unused = self.unused_included_frames();
        let stack = self.selected_stack();
        let (Some(stack), Some(folder)) = (stack, &mut self.folder) else {
            return;
        };
        if let Some(scanned) = folder.scanned_mut() {
            let frames = unused.iter().copied().collect();
            scanned.set_frame_use(stack, &frames, FrameUse::Excluded);
        }
        self.show_notice(format!("Excluded {} unused frames", unused.len()));
    }

    pub(super) fn handle_filmstrip_action(
        &mut self,
        action: FilmstripAction,
        egui_ctx: &egui::Context,
    ) {
        let stack = self.selected_stack();
        let (Some(folder), Some(stack)) = (&mut self.folder, stack) else {
            return;
        };
        match action {
            // While retouching, a frame is picked to copy from, one at a time.
            FilmstripAction::Click(frame, _) if self.retouch.is_some() => {
                if let Some(session) = &mut self.retouch {
                    session.pick_frame(frame);
                }
            }
            FilmstripAction::Click(frame, click) => {
                folder.click_frame(frame, click, egui_ctx);
                // Picking a frame means looking at frames.
                self.view = ViewMode::Frame;
            }
            FilmstripAction::ShowResult => self.view = ViewMode::Result,
            FilmstripAction::ShowDepth => self.view = ViewMode::Depth,
            FilmstripAction::Delete(frames) => self.delete_frames(stack, &frames, egui_ctx),
            FilmstripAction::SetUse(frames, frame_use) => {
                if let Some(scanned) = folder.scanned_mut() {
                    scanned.set_frame_use(stack, &frames, frame_use);
                }
            }
        }
    }
}
