//! Listing a folder's RAW files, reading their metadata and grouping them.

use std::path::Path;
use std::time::Instant;

use anyhow::Context as _;
use stack_core::{FocusStack, Frame, FrameGroups, JobContext, ResultCache, UnreadableFile};

use crate::display_text::{display_name, error_message};
use crate::excluded_frames::{ExcludedFrames, FrameUse};
use crate::found_result::{self, FoundResult};
use crate::selection::Selection;
use crate::stack_request::StackRequest;

/// The RAW files of a folder, grouped into focus stacks by their metadata.
pub struct ScannedFolder {
    /// Focus stacks and single images.
    pub groups: FrameGroups,
    /// Files whose metadata could not be read.
    pub unreadable: Vec<UnreadableFile>,
    /// Stacks that already have a result in the cache. Taken by the app once, right
    /// after the scan.
    pub found_results: Vec<FoundResult>,
    /// The frames left out of each stack, in step with `groups.stacks`.
    excluded: Vec<ExcludedFrames>,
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
        let excluded = exclusions_of_results(&groups.stacks, &found_results);
        let scanned = Self {
            groups,
            unreadable: scan.unreadable,
            found_results,
            excluded,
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

    /// The frames left out of the stack at `stack`, or `None` if there is no such stack.
    pub fn excluded(&self, stack: usize) -> Option<&ExcludedFrames> {
        self.excluded.get(stack)
    }

    /// Leaves the frame at `frame` of the stack at `stack` out of stacking, or puts it
    /// back. Returns how the frame is used now, or `None` if there is no such frame.
    pub fn toggle_excluded(&mut self, stack: usize, frame: usize) -> Option<FrameUse> {
        let frame_count = self.groups.stacks.get(stack)?.frames.len();
        if frame >= frame_count {
            return None;
        }
        let excluded = self.excluded.get_mut(stack)?;
        let frame_use = excluded.toggle(frame);
        tracing::info!(
            "Stack {}: frame {} {frame_use:?}, {} of {frame_count} frames included",
            stack + 1,
            frame + 1,
            excluded.included_count(frame_count)
        );
        Some(frame_use)
    }

    /// Leaves `frames` of the stack at `stack` out of stacking. Frames past its end
    /// are skipped.
    pub fn exclude_frames(&mut self, stack: usize, frames: &[usize]) {
        let (Some(frames_of_stack), Some(excluded)) =
            (self.groups.stacks.get(stack), self.excluded.get_mut(stack))
        else {
            return;
        };
        let frame_count = frames_of_stack.frames.len();
        for &frame in frames.iter().filter(|&&frame| frame < frame_count) {
            excluded.exclude(frame);
        }
        tracing::info!(
            "Stack {}: excluded {} frames, {} of {frame_count} frames included",
            stack + 1,
            frames.len(),
            excluded.included_count(frame_count)
        );
    }

    /// The included frames of the stack at `stack`, ready to stack, or `None` if
    /// there is no such stack.
    pub fn stack_request(&self, stack: usize) -> Option<StackRequest> {
        let frames = self.groups.stacks.get(stack)?;
        let stacked_frames = self.excluded.get(stack)?.included(frames.frames.len());
        Some(StackRequest {
            stack,
            // A stack's frame list holds only paths and capture info, so cloning it is cheap.
            frames: frames.clone(),
            stacked_frames,
            export_folder: None,
        })
    }

    /// Forgets the stack at `index` and its excluded frames. Stacks after it move up.
    pub fn remove_stack(&mut self, index: usize) {
        if index < self.groups.stacks.len() {
            self.groups.stacks.remove(index);
        }
        if index < self.excluded.len() {
            self.excluded.remove(index);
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

/// The frames each of `stacks` leaves out: none, except for a stack whose cached
/// result was made without some, so the filmstrip matches that result.
fn exclusions_of_results(stacks: &[FocusStack], found: &[FoundResult]) -> Vec<ExcludedFrames> {
    let mut excluded = vec![ExcludedFrames::default(); stacks.len()];
    for result in found {
        let (Some(slot), Some(stack)) = (excluded.get_mut(result.stack), stacks.get(result.stack))
        else {
            continue;
        };
        *slot = ExcludedFrames::all_but(&result.header.stacked_frames, stack.frames.len());
    }
    excluded
}

fn log_frames(frames: &[Frame]) {
    for frame in frames {
        tracing::debug!("  {}: {:?}", display_name(&frame.path), frame.info);
    }
}
