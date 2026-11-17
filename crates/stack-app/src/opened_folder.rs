//! The folder the user opened: its grouped RAW files, the selection, thumbnails and preview.

use std::path::PathBuf;

use eframe::egui;
use stack_core::{FocusStack, ResultCache};

use crate::background_job::BackgroundJob;
use crate::frame_preview::FramePreview;
use crate::scanned_folder::ScannedFolder;
use crate::selection::Selection;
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
    /// The selected library entry, whose file the viewer shows.
    pub selection: Option<Selection>,
    pub thumbnails: Thumbnails,
    /// The embedded preview of the selected file.
    pub preview: FramePreview,
}

impl OpenedFolder {
    /// Starts listing and grouping the RAW files in `path` on a background thread,
    /// and looking up which stacks already have a result in `cache`.
    pub fn open(
        path: PathBuf,
        cache: ResultCache,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<Self> {
        tracing::info!("Opening folder {}", path.display());

        let folder = path.clone();
        let job = BackgroundJob::spawn("folder-scan", egui_ctx, move |job| {
            ScannedFolder::scan(&folder, &cache, job)
        })?;

        Ok(Self {
            path,
            contents: FolderContents::Scanning(job),
            selection: None,
            thumbnails: Thumbnails::new(),
            preview: FramePreview::new(),
        })
    }

    /// Picks up the scan result, finished thumbnails and the preview. Call once per frame.
    ///
    /// When the scan finishes, the first stack is selected. After an error the
    /// folder has no usable contents.
    pub fn poll(&mut self, egui_ctx: &egui::Context) -> anyhow::Result<()> {
        self.thumbnails.poll(egui_ctx);
        self.preview.poll(egui_ctx);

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

    /// Selects the stack at `index`, showing its first frame, and starts loading its thumbnails.
    pub fn select_stack(&mut self, index: usize, egui_ctx: &egui::Context) {
        let FolderContents::Scanned(scanned) = &self.contents else {
            return;
        };
        let Some(stack) = scanned.groups.stacks.get(index) else {
            return;
        };
        let paths = stack.frames.iter().map(|frame| frame.path.as_path());
        self.thumbnails.request(paths, egui_ctx);
        let first_frame = Selection::StackFrame {
            stack: index,
            frame: 0,
        };
        self.select(first_frame, egui_ctx);
    }

    /// Shows the frame at `frame` of the selected stack.
    pub fn select_frame(&mut self, frame: usize, egui_ctx: &egui::Context) {
        let Some(Selection::StackFrame { stack, .. }) = self.selection else {
            return;
        };
        self.select(Selection::StackFrame { stack, frame }, egui_ctx);
    }

    /// Selects the single image at `index` and shows it.
    pub fn select_single(&mut self, index: usize, egui_ctx: &egui::Context) {
        self.select(Selection::Single(index), egui_ctx);
    }

    /// The selected stack and the index of its frame shown in the viewer, if a stack is selected.
    pub fn selected_stack(&self) -> Option<(&FocusStack, usize)> {
        let Some(Selection::StackFrame { stack, frame }) = self.selection else {
            return None;
        };
        let FolderContents::Scanned(scanned) = &self.contents else {
            return None;
        };
        Some((scanned.groups.stacks.get(stack)?, frame))
    }

    /// The files of the stack at `index`, in shot order, or `None` if there is no such stack.
    pub fn stack_paths(&self, index: usize) -> Option<Vec<PathBuf>> {
        let FolderContents::Scanned(scanned) = &self.contents else {
            return None;
        };
        let stack = scanned.groups.stacks.get(index)?;
        Some(
            stack
                .frames
                .iter()
                .map(|frame| frame.path.clone())
                .collect(),
        )
    }

    /// The folder's grouped files, once the scan has finished.
    pub fn scanned(&self) -> Option<&ScannedFolder> {
        match &self.contents {
            FolderContents::Scanned(scanned) => Some(scanned),
            FolderContents::Scanning(_) => None,
        }
    }

    /// The folder's grouped files, for changing, once the scan has finished.
    pub fn scanned_mut(&mut self) -> Option<&mut ScannedFolder> {
        match &mut self.contents {
            FolderContents::Scanned(scanned) => Some(scanned),
            FolderContents::Scanning(_) => None,
        }
    }

    /// Forgets the stack at `index`, e.g. after its files were moved to the Trash.
    ///
    /// If it was selected, the stack that takes its place in the list is selected instead.
    pub fn remove_stack(&mut self, index: usize, egui_ctx: &egui::Context) {
        let FolderContents::Scanned(scanned) = &mut self.contents else {
            return;
        };
        if index >= scanned.groups.stacks.len() {
            return;
        }
        scanned.remove_stack(index);
        let remaining = scanned.groups.stacks.len();

        let Some(selection) = self.selection else {
            return;
        };
        if let Some(shifted) = selection.after_stack_removed(index) {
            self.selection = Some(shifted);
            return;
        }
        // Show nothing rather than a file that is gone.
        self.selection = None;
        self.preview = FramePreview::new();
        // The next stack has moved up into this place; past the end, take the new last one.
        if let Some(last) = remaining.checked_sub(1) {
            self.select_stack(index.min(last), egui_ctx);
        }
    }

    /// Selects `selection` and starts loading its preview, if it points at a frame.
    fn select(&mut self, selection: Selection, egui_ctx: &egui::Context) {
        let FolderContents::Scanned(scanned) = &self.contents else {
            return;
        };
        let Some(frame) = scanned.frame(selection) else {
            return;
        };
        self.preview.show(&frame.path, egui_ctx);
        self.selection = Some(selection);
    }
}
