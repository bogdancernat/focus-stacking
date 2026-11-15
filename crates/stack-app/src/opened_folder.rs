//! The folder the user opened, and the RAW files found in it.

use std::path::PathBuf;
use std::time::Instant;

use anyhow::Context as _;
use eframe::egui;

use crate::background_job::BackgroundJob;

/// What is known so far about the files in the opened folder.
pub enum FolderContents {
    /// A background job is still listing the folder.
    Scanning(BackgroundJob<Vec<PathBuf>>),
    /// The `.ORF` files in the folder, sorted by name.
    Scanned(Vec<PathBuf>),
}

/// A folder opened from the library panel.
pub struct OpenedFolder {
    pub path: PathBuf,
    pub contents: FolderContents,
}

impl OpenedFolder {
    /// Starts listing the RAW files in `path` on a background thread.
    pub fn open(path: PathBuf, egui_ctx: &egui::Context) -> anyhow::Result<Self> {
        tracing::info!("Opening folder {}", path.display());

        let folder = path.clone();
        let job = BackgroundJob::spawn("folder-scan", egui_ctx, move |_| {
            let started = Instant::now();
            let raw_files = stack_core::find_raw_files(&folder).context("listing RAW files")?;
            tracing::info!(
                "Found {} RAW files in {:.0?}",
                raw_files.len(),
                started.elapsed()
            );
            Ok(raw_files)
        })?;

        Ok(Self {
            path,
            contents: FolderContents::Scanning(job),
        })
    }

    /// Picks up the scan result once the background job has finished.
    ///
    /// Call once per frame. After an error the folder has no usable contents.
    pub fn poll(&mut self) -> anyhow::Result<()> {
        let FolderContents::Scanning(job) = &mut self.contents else {
            return Ok(());
        };
        let Some(result) = job.poll() else {
            return Ok(());
        };
        self.contents = FolderContents::Scanned(result?);
        Ok(())
    }
}
