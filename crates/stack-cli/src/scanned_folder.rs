//! Listing a folder's RAW files, reading their metadata and grouping them, for any command.

use std::path::Path;
use std::time::Instant;

use anyhow::Context as _;
use stack_core::{FrameGroups, JobContext, UnreadableFile};

/// The RAW files of a folder, grouped into focus stacks by their metadata.
pub struct ScannedFolder {
    /// Focus stacks and single images.
    pub groups: FrameGroups,
    /// Files whose metadata could not be read.
    pub unreadable: Vec<UnreadableFile>,
}

impl ScannedFolder {
    /// Lists the RAW files in `folder`, reads their metadata in parallel and groups them.
    pub fn scan(folder: &Path) -> anyhow::Result<Self> {
        let started = Instant::now();
        let raw_files = stack_core::find_raw_files(folder).context("cannot list RAW files")?;
        let file_count = raw_files.len();
        let scan = stack_core::scan_frames(raw_files, &JobContext::detached())?;
        tracing::info!(
            "Scanned {file_count} RAW files in {:.0?}",
            started.elapsed()
        );
        Ok(Self {
            groups: stack_core::group_frames(scan.frames),
            unreadable: scan.unreadable,
        })
    }
}
