//! Saving a stacked result as a 16-bit TIFF, on a background thread.

use std::path::{Path, PathBuf};

use anyhow::Context as _;
use eframe::egui;
use stack_core::{CaptureInfo, FocusStack, Frame, LinearImage, ResultCache};

use crate::background_job::BackgroundJob;
use crate::stack_result::StoredResult;

/// Extension of exported files.
const EXTENSION: &str = "tif";

/// A TIFF being written in the background.
pub struct Export {
    /// Where it is being written.
    pub path: PathBuf,
    job: BackgroundJob<()>,
}

impl Export {
    /// Starts writing the `stored` result to `path`, replacing any file there, with
    /// the metadata of `capture`, the stack's reference frame. A cached result is read
    /// back from `cache` first.
    pub fn start(
        stored: StoredResult,
        cache: ResultCache,
        capture: Option<CaptureInfo>,
        path: PathBuf,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<Self> {
        let target = path.clone();
        let job = BackgroundJob::spawn("export", egui_ctx, move |_| {
            stored
                .read(&cache, |image, _| {
                    stack_core::write_tiff(image, capture.as_ref(), &target)
                })?
                .with_context(|| format!("cannot save {}", target.display()))
        })?;
        Ok(Self { path, job })
    }

    /// Returns the outcome once the file is written. Call once per frame.
    pub fn poll(&mut self) -> Option<anyhow::Result<()>> {
        self.job.poll()
    }
}

/// Saves `image`, the result of `stack`, in `folder` under its default name, and
/// returns where. Never replaces a file: a clash gets a ` (2)` suffix, or the next
/// free number. `stacked` are the frames it was stacked from; the TIFF takes its
/// reference frame's metadata. Slow: call it off the UI thread.
pub fn save_in_folder(
    image: &LinearImage,
    stack: &FocusStack,
    stacked: &FocusStack,
    folder: &Path,
) -> anyhow::Result<PathBuf> {
    let path = unused_path(folder, &default_file_name(stack));
    let capture = stacked.reference_frame().map(|frame| &frame.info);
    stack_core::write_tiff(image, capture, &path)
        .with_context(|| format!("cannot save {}", path.display()))?;
    Ok(path)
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

/// The suggested file name for `stack`'s result, from its first and last files,
/// such as `P9150001-P9150020.tif`.
pub fn default_file_name(stack: &FocusStack) -> String {
    let stem = |frame: Option<&Frame>| {
        let stem = frame?.path.file_stem()?;
        Some(stem.to_string_lossy().into_owned())
    };
    match (stem(stack.frames.first()), stem(stack.frames.last())) {
        (Some(first), Some(last)) if first != last => format!("{first}-{last}.{EXTENSION}"),
        (Some(first), _) => format!("{first}.{EXTENSION}"),
        (None, _) => format!("stack.{EXTENSION}"),
    }
}
