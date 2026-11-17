//! Stack All: stacking the selected stacks, or all of them, one after another, and
//! saving each result as a TIFF.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Context as _;
use eframe::egui;

use super::StackerApp;
use crate::excluded_frames::MIN_STACKED_FRAMES;
use crate::export_name::export_file_name;
use crate::stack_queue::{RunEnd, StackQueue};
use crate::stack_request::{ExportTo, StackRequest};
use crate::stack_run::StackRun;
use crate::ui::library_footer::{BatchButton, BatchScope};

/// Name of the folder, inside the opened one, that the TIFFs are saved in by default.
const DEFAULT_OUTPUT_FOLDER: &str = "Stacked";

impl StackerApp {
    /// What the library's Stack All button can do: stack the selected stacks when
    /// there are several, otherwise all of them.
    pub(super) fn batch_button(&self) -> BatchButton {
        if self.stack_run.is_some() {
            return BatchButton::Unavailable("Wait for the running stack to finish, or cancel it");
        }
        if self.gpu.is_none() {
            return BatchButton::Unavailable("Stacking needs a GPU, and none was found");
        }
        let Some(folder) = &self.folder else {
            return BatchButton::Unavailable("Pick a folder in the library first");
        };
        let stack_count = folder
            .scanned()
            .map_or(0, |scanned| scanned.groups.stacks.len());
        if stack_count == 0 {
            return BatchButton::Unavailable("This folder has no focus stacks");
        }
        match folder.selected_stacks.len() {
            count if count >= 2 => BatchButton::Ready(BatchScope::Selected(count)),
            _ => BatchButton::Ready(BatchScope::All(stack_count)),
        }
    }

    /// Asks where to save the TIFFs, then starts stacking the button's stacks.
    pub(super) fn start_batch(&mut self, egui_ctx: &egui::Context) {
        let BatchButton::Ready(scope) = self.batch_button() else {
            return;
        };
        let Some(folder) = &self.folder else {
            return;
        };
        let stacks: Vec<usize> = match scope {
            BatchScope::Selected(_) => folder.selected_stacks.iter().collect(),
            BatchScope::All(count) => (0..count).collect(),
        };
        let Some(output_folder) = pick_output_folder(&folder.path) else {
            return;
        };
        tracing::info!(
            "Stack All: {} stacks into {}",
            stacks.len(),
            output_folder.display()
        );
        self.queue = Some(StackQueue::new(stacks, output_folder));
        self.last_error = None;
        self.notice = None;
        self.start_next_in_batch(egui_ctx);
    }

    /// Counts how the batch's running stack ended, then starts the next one. Does
    /// nothing outside Stack All. Call whenever a stack run ends.
    pub(super) fn continue_batch(&mut self, end: RunEnd, egui_ctx: &egui::Context) {
        let Some(queue) = &mut self.queue else {
            return;
        };
        queue.record(end);
        self.start_next_in_batch(egui_ctx);
    }

    /// Follows the removal of the stack at `removed` from the folder. If the batch's
    /// running stack was removed, its run is gone, so the next stack starts.
    pub(super) fn batch_after_stack_removed(&mut self, removed: usize, egui_ctx: &egui::Context) {
        let Some(queue) = &mut self.queue else {
            return;
        };
        queue.after_stack_removed(removed);
        if self.stack_run.is_none() {
            queue.forget_running();
            self.start_next_in_batch(egui_ctx);
        }
    }

    /// Starts the batch's next stack, counting any that can't start as failed. Ends
    /// the batch with a summary once no stack is left.
    fn start_next_in_batch(&mut self, egui_ctx: &egui::Context) {
        while let Some(queue) = &mut self.queue {
            let Some(stack) = queue.next_stack() else {
                let summary = queue.summary();
                self.queue = None;
                self.show_notice(summary);
                return;
            };
            let output_folder = queue.output_folder.clone();
            match self.start_batch_run(stack, output_folder, egui_ctx) {
                Ok(run) => {
                    self.stack_run = Some(run);
                    return;
                }
                Err(error) => {
                    self.show_error(&error);
                    if let Some(queue) = &mut self.queue {
                        queue.record(RunEnd::Failed);
                    }
                }
            }
        }
    }

    /// Starts stacking the stack at `stack`, to be saved in `output_folder`.
    fn start_batch_run(
        &self,
        stack: usize,
        output_folder: PathBuf,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<StackRun> {
        let number = stack + 1;
        let gpu = self.gpu.as_ref().context("stacking needs a GPU")?;
        let request = self
            .folder
            .as_ref()
            .and_then(|folder| folder.scanned()?.stack_request(stack))
            .with_context(|| format!("Stack {number} is gone"))?;
        if request.stacked_frames.len() < MIN_STACKED_FRAMES {
            anyhow::bail!("Stack {number} has fewer than 2 frames included, so it was skipped");
        }
        let file_name = export_file_name(&request.frames, self.stack_name(stack));
        let export = ExportTo {
            folder: output_folder,
            file_name,
        };
        let request = StackRequest {
            export: Some(export),
            ..request
        };
        let cache = self.cache.clone();
        StackRun::start(gpu.clone(), request, self.settings, cache, egui_ctx)
            .with_context(|| format!("cannot start Stack {number}"))
    }
}

/// Asks where to save the TIFFs, starting in `<folder>/Stacked`, which is created
/// for the purpose. Returns `None` if the user cancels.
pub(super) fn pick_output_folder(folder: &Path) -> Option<PathBuf> {
    let default = folder.join(DEFAULT_OUTPUT_FOLDER);
    // On a read-only card it can't be created; the dialog then starts in `folder`.
    let created = !default.exists() && fs::create_dir(&default).is_ok();
    let start = if default.is_dir() { &default } else { folder };
    // The native dialog is modal, so blocking this frame until it closes is fine.
    let picked = rfd::FileDialog::new()
        .set_title("Save the Stacked TIFFs In")
        .set_directory(start)
        .pick_folder();
    if created && picked.as_deref() != Some(default.as_path()) {
        // Best effort: it only goes if still empty, so nothing of the user's is lost.
        let _ = fs::remove_dir(&default);
    }
    picked
}
