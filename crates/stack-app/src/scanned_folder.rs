//! Listing a folder's RAW files, reading their metadata and grouping them.

use std::path::Path;
use std::time::Instant;

use anyhow::Context as _;
use stack_core::{Frame, FrameGroups, JobContext, ResultCache, UnreadableFile};

use crate::display_text::{display_name, error_message};
use crate::found_result::{self, FoundResult};
use crate::selection::Selection;

/// The RAW files of a folder, grouped into focus stacks by their metadata.
pub struct ScannedFolder {
    /// Focus stacks and single images.
    pub groups: FrameGroups,
    /// Files whose metadata could not be read.
    pub unreadable: Vec<UnreadableFile>,
    /// Stacks that already have a result in the cache. Taken by the app once, right
    /// after the scan.
    pub found_results: Vec<FoundResult>,
}

impl ScannedFolder {
    /// Lists the folder's RAW files, reads their metadata in parallel and groups them,
    /// then looks up which stacks already have a result in `cache`.
    ///
    /// Runs on a background job's thread.
    pub fn scan(folder: &Path, cache: &ResultCache, job: &JobContext) -> anyhow::Result<Self> {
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

        let groups = stack_core::group_frames(scan.frames);
        let found_results = found_result::find_cached_results(&groups.stacks, cache);
        let scanned = Self {
            groups,
            unreadable: scan.unreadable,
            found_results,
        };
        scanned.log_groups();
        Ok(scanned)
    }

    /// Whether the folder holds no RAW files at all.
    pub fn is_empty(&self) -> bool {
        self.groups.stacks.is_empty()
            && self.groups.singles.is_empty()
            && self.unreadable.is_empty()
    }

    /// The frame that `selection` points at, or `None` if it is out of range.
    pub fn frame(&self, selection: Selection) -> Option<&Frame> {
        match selection {
            Selection::StackFrame { stack, frame } => {
                self.groups.stacks.get(stack)?.frames.get(frame)
            }
            Selection::Single(index) => self.groups.singles.get(index),
        }
    }

    /// The files the library shows a thumbnail for: each stack's first frame, then each single image.
    pub fn library_entry_paths(&self) -> impl Iterator<Item = &Path> {
        let stack_firsts = self
            .groups
            .stacks
            .iter()
            .filter_map(|stack| stack.frames.first());
        stack_firsts
            .chain(&self.groups.singles)
            .map(|frame| frame.path.as_path())
    }

    /// Logs what grouping found, so the user can paste it into a bug report.
    fn log_groups(&self) {
        for (index, stack) in self.groups.stacks.iter().enumerate() {
            let first_shot = stack.first_shot().map(|shot| shot.0);
            tracing::info!(
                "Stack {}: {} frames, first shot {first_shot:?}",
                index + 1,
                stack.frames.len()
            );
            log_frames(&stack.frames);
        }

        tracing::info!("{} single images", self.groups.singles.len());
        log_frames(&self.groups.singles);

        for file in &self.unreadable {
            let name = display_name(&file.path);
            let message = error_message(&file.error);
            tracing::warn!("{name}: cannot read metadata: {message}");
        }
    }
}

fn log_frames(frames: &[Frame]) {
    for frame in frames {
        tracing::debug!("  {}: {:?}", display_name(&frame.path), frame.info);
    }
}
