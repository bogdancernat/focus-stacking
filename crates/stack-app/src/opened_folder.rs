//! The folder the user opened, and its RAW files grouped into focus stacks.

use std::borrow::Cow;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::Context as _;
use eframe::egui;
use stack_core::{Frame, FrameGroups, JobContext, UnreadableFile};

use crate::background_job::BackgroundJob;

/// What is known so far about the files in the opened folder.
pub enum FolderContents {
    /// A background job is still listing the folder and reading metadata.
    Scanning(BackgroundJob<ScannedFolder>),
    /// The folder's RAW files, grouped.
    Scanned(ScannedFolder),
}

/// The RAW files of a folder, grouped into focus stacks by their metadata.
pub struct ScannedFolder {
    /// Focus stacks and single images.
    pub groups: FrameGroups,
    /// Files whose metadata could not be read.
    pub unreadable: Vec<UnreadableFile>,
}

impl ScannedFolder {
    /// Whether the folder holds no RAW files at all.
    pub fn is_empty(&self) -> bool {
        self.groups.stacks.is_empty()
            && self.groups.singles.is_empty()
            && self.unreadable.is_empty()
    }
}

/// A folder opened from the library panel.
pub struct OpenedFolder {
    pub path: PathBuf,
    pub contents: FolderContents,
}

impl OpenedFolder {
    /// Starts listing and grouping the RAW files in `path` on a background thread.
    pub fn open(path: PathBuf, egui_ctx: &egui::Context) -> anyhow::Result<Self> {
        tracing::info!("Opening folder {}", path.display());

        let folder = path.clone();
        let job = BackgroundJob::spawn("folder-scan", egui_ctx, move |job| {
            scan_folder(&folder, job)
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

/// Lists the folder's RAW files, reads their metadata in parallel and groups them.
fn scan_folder(folder: &Path, job: &JobContext) -> anyhow::Result<ScannedFolder> {
    let started = Instant::now();
    let raw_files = stack_core::find_raw_files(folder).context("listing RAW files")?;
    let file_count = raw_files.len();
    tracing::info!("Found {file_count} RAW files in {:.0?}", started.elapsed());

    let started = Instant::now();
    let scan = stack_core::scan_frames(raw_files, job)?;
    tracing::info!(
        "Read metadata of {file_count} files in {:.0?}",
        started.elapsed()
    );

    let scanned = ScannedFolder {
        groups: stack_core::group_frames(scan.frames),
        unreadable: scan.unreadable,
    };
    log_groups(&scanned);
    Ok(scanned)
}

/// Logs what grouping found, so the user can paste it into a bug report.
fn log_groups(folder: &ScannedFolder) {
    for (index, stack) in folder.groups.stacks.iter().enumerate() {
        let first_shot = stack.first_shot().map(|shot| shot.0);
        tracing::info!(
            "Stack {}: {} frames, first shot {first_shot:?}",
            index + 1,
            stack.frames.len()
        );
        log_frames(&stack.frames);
    }

    tracing::info!("{} single images", folder.groups.singles.len());
    log_frames(&folder.groups.singles);

    for file in &folder.unreadable {
        let name = display_name(&file.path);
        let message = error_message(&file.error);
        tracing::warn!("{name}: cannot read metadata: {message}");
    }
}

fn log_frames(frames: &[Frame]) {
    for frame in frames {
        tracing::debug!("  {}: {:?}", display_name(&frame.path), frame.info);
    }
}

/// An error followed by all its causes, on one line.
pub fn error_message(error: &(dyn Error + 'static)) -> String {
    let messages: Vec<String> = anyhow::Chain::new(error).map(ToString::to_string).collect();
    messages.join(": ")
}

/// The last component of `path`, or the whole path for a root such as `/`.
pub fn display_name(path: &Path) -> Cow<'_, str> {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
}
