//! Watching the opened folder for added, changed and deleted RAW files.
//!
//! The folder is listed every few seconds rather than watched through macOS file
//! events: that also works on memory cards and network drives, and takes no extra crate.

use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use eframe::egui;
use stack_core::{Cancelled, JobContext, ResultCache};

use crate::background_job::BackgroundJob;
use crate::folder_snapshot::FolderSnapshot;
use crate::scanned_folder::ScannedFolder;

/// How often the folder is listed. A change must also last this long before the folder
/// is scanned again, so files still being copied aren't read half-written. Longer
/// shows changes later; shorter may scan between two files of a slow copy.
const POLL_INTERVAL: Duration = Duration::from_secs(2);

/// Waits in the background until the RAW files in `folder` are no longer as in
/// `known`, then scans the folder again.
pub fn rescan_on_change(
    folder: PathBuf,
    known: FolderSnapshot,
    cache: ResultCache,
    egui_ctx: &egui::Context,
) -> anyhow::Result<BackgroundJob<ScannedFolder>> {
    BackgroundJob::spawn("folder-watch", egui_ctx, move |job| {
        wait_for_change(&folder, &known, job)?;
        tracing::info!("{} changed, scanning it again", folder.display());
        ScannedFolder::scan(&folder, &cache, job)
    })
}

/// Returns once the files in `folder` differ from `known` and have stopped changing.
///
/// A folder that can't be listed, e.g. because its card was ejected, counts as
/// unchanged, so what it held stays on screen until it is back.
fn wait_for_change(
    folder: &Path,
    known: &FolderSnapshot,
    job: &JobContext,
) -> Result<(), Cancelled> {
    let mut previous = None;
    loop {
        thread::sleep(POLL_INTERVAL);
        job.check_cancelled()?;
        let current = FolderSnapshot::take(folder).ok();
        if let Some(files) = &current
            && files != known
            && current == previous
        {
            return Ok(());
        }
        previous = current;
    }
}
