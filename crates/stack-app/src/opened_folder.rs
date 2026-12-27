//! The folder the user opened: its grouped RAW files, the selection, thumbnails and preview.

mod piling;
mod removing;
mod rescanning;
mod selecting;
mod selecting_frames;
mod selecting_singles;

use std::path::PathBuf;

use eframe::egui;
use stack_core::{CacheKey, ResultCache};

use crate::background_job::BackgroundJob;
use crate::frame_preview::FramePreview;
use crate::image_pile::ImagePile;
use crate::result_thumbnails::ResultThumbnails;
use crate::scanned_folder::ScannedFolder;
use crate::selected_entries::SelectedEntries;
use crate::selection::Selection;
use crate::stack_filter::StackFilter;
use crate::thumbnails::{LARGE_THUMBNAIL_EDGE, THUMBNAIL_EDGE, Thumbnails};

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
    pub selected_stacks: SelectedEntries,
    /// The single images selected in the library. Always holds the shown image, if a
    /// single image is shown, and nothing while a stack is.
    pub selected_singles: SelectedEntries,
    /// The frames of the shown stack selected in the filmstrip. Always holds the shown
    /// frame, if a stack is shown.
    pub selected_frames: SelectedEntries,
    pub thumbnails: Thumbnails,
    /// The prints the viewer shows while several entries are selected.
    pub pile: ImagePile,
    /// The images on those prints: larger than thumbnails, so only those are kept.
    pub pile_images: Thumbnails,
    /// The results on the prints of stacks that have one, as large.
    pub pile_results: ResultThumbnails,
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

        let result_thumbnails = ResultThumbnails::new(cache.clone(), THUMBNAIL_EDGE);
        let pile_results = ResultThumbnails::new(cache.clone(), LARGE_THUMBNAIL_EDGE);
        let folder = path.clone();
        let scan_cache = cache.clone();
        let job = BackgroundJob::spawn("folder-scan", egui_ctx, move |job| {
            ScannedFolder::scan(&folder, &scan_cache, job)
        })?;

        Ok(Self {
            path,
            contents: FolderContents::Scanning(job),
            selection: None,
            selected_stacks: SelectedEntries::default(),
            selected_singles: SelectedEntries::default(),
            selected_frames: SelectedEntries::default(),
            thumbnails: Thumbnails::new(THUMBNAIL_EDGE),
            pile: ImagePile::default(),
            pile_images: Thumbnails::new(LARGE_THUMBNAIL_EDGE),
            pile_results,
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
        self.pile_images.poll(egui_ctx);
        self.pile_results.poll(egui_ctx);
        self.follow_pile(egui_ctx);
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

    /// Forgets the thumbnails of the result under `key`, because it changed or went.
    pub fn forget_result_thumbnails(&mut self, key: CacheKey) {
        self.result_thumbnails.forget(key);
        self.pile_results.forget(key);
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
}
