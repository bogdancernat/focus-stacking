//! The folder the user opened: its grouped RAW files, the selected stack and thumbnails.

use std::path::PathBuf;

use eframe::egui;
use stack_core::FocusStack;

use crate::background_job::BackgroundJob;
use crate::scanned_folder::ScannedFolder;
use crate::thumbnails::Thumbnails;

/// What is known so far about the files in the opened folder.
pub enum FolderContents {
    /// A background job is still listing the folder and reading metadata.
    Scanning(BackgroundJob<ScannedFolder>),
    /// The folder's RAW files, grouped.
    Scanned(ScannedFolder),
}

/// A folder opened from the library panel.
pub struct OpenedFolder {
    pub path: PathBuf,
    pub contents: FolderContents,
    /// Index into the scanned stacks of the stack shown in the filmstrip.
    pub selected_stack_index: Option<usize>,
    pub thumbnails: Thumbnails,
}

impl OpenedFolder {
    /// Starts listing and grouping the RAW files in `path` on a background thread.
    pub fn open(path: PathBuf, egui_ctx: &egui::Context) -> anyhow::Result<Self> {
        tracing::info!("Opening folder {}", path.display());

        let folder = path.clone();
        let job = BackgroundJob::spawn("folder-scan", egui_ctx, move |job| {
            ScannedFolder::scan(&folder, job)
        })?;

        Ok(Self {
            path,
            contents: FolderContents::Scanning(job),
            selected_stack_index: None,
            thumbnails: Thumbnails::new(),
        })
    }

    /// Picks up the scan result and finished thumbnails. Call once per frame.
    ///
    /// When the scan finishes, the first stack is selected. After an error the
    /// folder has no usable contents.
    pub fn poll(&mut self, egui_ctx: &egui::Context) -> anyhow::Result<()> {
        self.thumbnails.poll(egui_ctx);

        let FolderContents::Scanning(job) = &mut self.contents else {
            return Ok(());
        };
        let Some(result) = job.poll() else {
            return Ok(());
        };
        let scanned = result?;
        self.thumbnails
            .request(scanned.library_entry_paths(), egui_ctx);
        let has_stacks = !scanned.groups.stacks.is_empty();
        self.contents = FolderContents::Scanned(scanned);
        if has_stacks {
            self.select_stack(0, egui_ctx);
        }
        Ok(())
    }

    /// Shows the stack at `index` in the filmstrip and starts loading its thumbnails.
    pub fn select_stack(&mut self, index: usize, egui_ctx: &egui::Context) {
        let FolderContents::Scanned(scanned) = &self.contents else {
            return;
        };
        let Some(stack) = scanned.groups.stacks.get(index) else {
            return;
        };
        let paths = stack.frames.iter().map(|frame| frame.path.as_path());
        self.thumbnails.request(paths, egui_ctx);
        self.selected_stack_index = Some(index);
    }

    /// The stack shown in the filmstrip, if any.
    pub fn selected_stack(&self) -> Option<&FocusStack> {
        let FolderContents::Scanned(scanned) = &self.contents else {
            return None;
        };
        scanned.groups.stacks.get(self.selected_stack_index?)
    }
}
