//! Saving a stacked result as a 16-bit TIFF, on a background thread.

use std::path::PathBuf;

use anyhow::Context as _;
use eframe::egui;
use stack_core::{CaptureInfo, FocusStack, Frame, ResultCache};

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
