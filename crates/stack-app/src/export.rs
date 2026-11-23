//! Saving stacked results as 16-bit TIFFs, on a background thread.

use std::path::{Path, PathBuf};

use anyhow::Context as _;
use eframe::egui;
use stack_core::{CacheKey, CaptureInfo, JobContext, Progress, ResultCache, Stage};

use crate::background_job::BackgroundJob;
use crate::stack_result::StoredResult;

/// One result to save, and where.
pub struct ExportItem {
    /// The key of the stack the result is of, to record where it was saved.
    /// `None` if the stack's files couldn't be read.
    pub key: Option<CacheKey>,
    pub stored: StoredResult,
    /// The metadata of the stack's reference frame, for the TIFF's Exif.
    pub capture: Option<CaptureInfo>,
    pub to: ExportTarget,
}

/// A file name in a folder, for one of several results saved together.
pub struct ExportTo {
    pub folder: PathBuf,
    /// The TIFF's name. A number is added if a file of that name exists.
    pub file_name: String,
}

/// Where a result is saved.
pub enum ExportTarget {
    /// This file, replacing any file there, as picked in a save dialog.
    File(PathBuf),
    /// A file named as asked in a folder, never replacing one.
    InFolder(ExportTo),
}

/// A TIFF that was written.
pub struct SavedFile {
    /// The key of the stack whose result it holds, as its [`ExportItem`] gave it.
    pub key: Option<CacheKey>,
    pub path: PathBuf,
}

/// TIFFs being written in the background, one after another.
pub struct Export {
    /// How many are being written.
    pub count: usize,
    job: BackgroundJob<Vec<SavedFile>>,
}

impl Export {
    /// Starts writing `items`, in order, reading cached results back from `cache` first.
    pub fn start(
        items: Vec<ExportItem>,
        cache: ResultCache,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<Self> {
        let count = items.len();
        let job = BackgroundJob::spawn("export", egui_ctx, move |job: &JobContext| {
            let mut written = Vec::with_capacity(count);
            for (index, item) in items.into_iter().enumerate() {
                job.report(Progress::new(Stage::Exporting, index, count));
                written.push(write_item(item, &cache)?);
            }
            Ok(written)
        })?;
        Ok(Self { count, job })
    }

    /// How far along the writing is, once it has reported.
    pub fn progress(&self) -> Option<Progress> {
        self.job.progress()
    }

    /// Returns the files written, once all are. Call once per frame.
    pub fn poll(&mut self) -> Option<anyhow::Result<Vec<SavedFile>>> {
        self.job.poll()
    }
}

/// Writes `item`, and returns where. Slow: call it off the UI thread.
fn write_item(item: ExportItem, cache: &ResultCache) -> anyhow::Result<SavedFile> {
    let path = match item.to {
        ExportTarget::File(path) => path,
        ExportTarget::InFolder(to) => unused_path(&to.folder, &to.file_name),
    };
    item.stored
        .read(cache, |image, _| {
            stack_core::write_tiff(image, item.capture.as_ref(), &path)
        })?
        .with_context(|| format!("cannot save {}", path.display()))?;
    Ok(SavedFile {
        key: item.key,
        path,
    })
}

/// `name` in `folder`, or if a file of that name exists, the first of `name (2)`,
/// `name (3)`, … that doesn't.
fn unused_path(folder: &Path, name: &str) -> PathBuf {
    let path = folder.join(name);
    if !path.exists() {
        return path;
    }
    let name = Path::new(name);
    let stem = name.file_stem().unwrap_or_default().to_string_lossy();
    let extension = name.extension().unwrap_or_default().to_string_lossy();
    let mut number = 2;
    loop {
        let candidate = folder.join(format!("{stem} ({number}).{extension}"));
        if !candidate.exists() {
            return candidate;
        }
        number += 1;
    }
}
