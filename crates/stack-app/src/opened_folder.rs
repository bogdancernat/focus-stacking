//! The folder the user opened, and the RAW files found in it.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::Context as _;
use eframe::egui;
use stack_core::{Cancelled, JobContext, Progress, Stage};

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
        let job = BackgroundJob::spawn("folder-scan", egui_ctx, move |job| {
            let started = Instant::now();
            let raw_files = stack_core::find_raw_files(&folder).context("listing RAW files")?;
            tracing::info!(
                "Found {} RAW files in {:.0?}",
                raw_files.len(),
                started.elapsed()
            );
            log_capture_info(&raw_files, job)?;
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

/// Reads and logs each file's capture info, so it can be checked with `RUST_LOG=debug`.
fn log_capture_info(raw_files: &[PathBuf], job: &JobContext) -> Result<(), Cancelled> {
    let started = Instant::now();
    for (index, path) in raw_files.iter().enumerate() {
        job.check_cancelled()?;
        let name = file_name(path);
        match stack_core::read_capture_info(path) {
            Ok(info) => tracing::debug!("{name}: {info:?}"),
            Err(error) => {
                let error = anyhow::Error::from(error);
                tracing::warn!("{name}: cannot read capture info: {error:#}");
            }
        }
        job.report(Progress::new(Stage::Scanning, index + 1, raw_files.len()));
    }
    tracing::info!(
        "Read capture info of {} files in {:.0?}",
        raw_files.len(),
        started.elapsed()
    );
    Ok(())
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
