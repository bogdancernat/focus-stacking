//! The folder the user opened: its grouped RAW files, the selection, thumbnails and preview.

mod rescanning;
mod selecting;

use std::path::PathBuf;

use eframe::egui;
use stack_core::ResultCache;

use crate::background_job::BackgroundJob;
use crate::frame_preview::FramePreview;
use crate::result_thumbnails::ResultThumbnails;
use crate::scanned_folder::ScannedFolder;
use crate::selected_stacks::SelectedStacks;
use crate::selection::{Selection, index_after_removal};
use crate::stack_filter::StackFilter;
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
    /// The library entry the viewer shows.
    pub selection: Option<Selection>,
    /// The stacks selected in the library. Always holds the shown stack, if a stack
    /// is shown, and nothing while a single image is.
    pub selected_stacks: SelectedStacks,
    pub thumbnails: Thumbnails,
    /// The thumbnails of its stacks' results.
    pub result_thumbnails: ResultThumbnails,
    /// Which stacks the library shows. Back to All for each folder opened.
    pub stack_filter: StackFilter,
    /// The embedded preview of the selected file.
    pub preview: FramePreview,
    /// Where the results of its stacks are looked up when it is scanned again.
    cache: ResultCache,
    /// Scans the folder again once its files change. `None` until the next frame
    /// starts it.
    watch: Option<BackgroundJob<ScannedFolder>>,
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

        let result_thumbnails = ResultThumbnails::new(cache.clone());
        let folder = path.clone();
        let scan_cache = cache.clone();
        let job = BackgroundJob::spawn("folder-scan", egui_ctx, move |job| {
            ScannedFolder::scan(&folder, &scan_cache, job)
        })?;

        Ok(Self {
            path,
            contents: FolderContents::Scanning(job),
            selection: None,
            selected_stacks: SelectedStacks::default(),
            thumbnails: Thumbnails::new(),
            result_thumbnails,
            stack_filter: StackFilter::default(),
            preview: FramePreview::new(),
            cache,
            watch: None,
        })
    }

    /// Picks up the scan result, finished thumbnails and the preview. Call once per frame.
    ///
    /// When the scan finishes, the first stack is selected. After an error the
    /// folder has no usable contents.
    pub fn poll(&mut self, egui_ctx: &egui::Context) -> anyhow::Result<()> {
        self.thumbnails.poll(egui_ctx);
        self.result_thumbnails.poll(egui_ctx);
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

    /// The files of the stack at `index`, in shot order, or `None` if there is no such stack.
    pub fn stack_paths(&self, index: usize) -> Option<Vec<PathBuf>> {
        let stack = self.scanned()?.groups.stacks.get(index)?;
        Some(
            stack
                .frames
                .iter()
                .map(|frame| frame.path.clone())
                .collect(),
        )
    }

    /// The file of the single image at `index`, or `None` if there is no such image.
    pub fn single_path(&self, index: usize) -> Option<PathBuf> {
        let single = self.scanned()?.groups.singles.get(index)?;
        Some(single.path.clone())
    }

    /// Forgets the single image at `index`, e.g. after it was moved to the Trash.
    ///
    /// If it was shown, the image that takes its place in the list is shown instead.
    pub fn remove_single(&mut self, index: usize, egui_ctx: &egui::Context) {
        let Some(scanned) = self.scanned_mut() else {
            return;
        };
        let singles = &mut scanned.groups.singles;
        if index >= singles.len() {
            return;
        }
        singles.remove(index);
        let remaining = singles.len();
        // A rescan under way may still list the file, and would bring it back.
        self.watch = None;

        let Some(Selection::Single(shown)) = self.selection else {
            return;
        };
        if let Some(shifted) = index_after_removal(shown, index) {
            self.selection = Some(Selection::Single(shifted));
            return;
        }
        // Show nothing rather than a file that is gone.
        self.selection = None;
        self.preview = FramePreview::new();
        // The next image has moved up into this place; past the end, take the new last one.
        if let Some(last) = remaining.checked_sub(1) {
            self.select_single(index.min(last), egui_ctx);
        }
    }

    /// Forgets the stack at `index`, e.g. after its files were moved to the Trash.
    ///
    /// If it was shown, the stack that takes its place in the list is selected instead.
    pub fn remove_stack(&mut self, index: usize, egui_ctx: &egui::Context) {
        let Some(scanned) = self.scanned_mut() else {
            return;
        };
        if index >= scanned.groups.stacks.len() {
            return;
        }
        scanned.remove_stack(index);
        let remaining = scanned.groups.stacks.len();
        // A rescan under way may still list the files, and would bring them back.
        self.watch = None;
        self.selected_stacks = self.selected_stacks.after_stack_removed(index);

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
}
