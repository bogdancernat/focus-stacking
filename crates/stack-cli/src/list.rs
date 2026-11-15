//! The `list` command: prints a folder's focus stacks, single images and unreadable files.

use std::io::{self, Write};
use std::path::Path;

use anyhow::Context as _;
use stack_core::{FocusStack, Frame, FrameGroups, UnreadableFile};

use crate::scanned_folder::ScannedFolder;

/// Scans `folder` and prints how its RAW files group into stacks.
pub fn run(folder: &Path) -> anyhow::Result<()> {
    let folder = ScannedFolder::scan(folder)?;
    let mut out = io::stdout().lock();
    write_groups(&mut out, &folder.groups, &folder.unreadable).context("cannot write the listing")
}

fn write_groups(
    out: &mut impl Write,
    groups: &FrameGroups,
    unreadable: &[UnreadableFile],
) -> io::Result<()> {
    writeln!(out, "Stacks: {}", groups.stacks.len())?;
    for (index, stack) in groups.stacks.iter().enumerate() {
        write_stack(out, index + 1, stack)?;
    }

    writeln!(out, "Single images: {}", groups.singles.len())?;
    for frame in &groups.singles {
        writeln!(out, "  {}", describe_frame(frame))?;
    }

    writeln!(out, "Unreadable files: {}", unreadable.len())?;
    for file in unreadable {
        write_unreadable(out, file)?;
    }
    Ok(())
}

/// Writes e.g. `  1. 20 frames: a.ORF (…) to t.ORF (…)`, plus a warning if the start is missing.
fn write_stack(out: &mut impl Write, number: usize, stack: &FocusStack) -> io::Result<()> {
    let (Some(first), Some(last)) = (stack.frames.first(), stack.frames.last()) else {
        return writeln!(out, "  {number}. no frames");
    };
    writeln!(
        out,
        "  {number}. {} frames: {} to {}",
        stack.frames.len(),
        describe_frame(first),
        describe_frame(last)
    )?;
    if let Some(shot) = stack.first_shot().filter(|shot| shot.0 > 1) {
        writeln!(
            out,
            "     warning: starts at shot {}, so earlier frames are missing",
            shot.0
        )?;
    }
    Ok(())
}

/// The frame's path and capture time, e.g. `test-images/P1010001.ORF (2026-11-15 09:41:07)`.
fn describe_frame(frame: &Frame) -> String {
    format!("{} ({})", frame.path.display(), frame.info.capture_time)
}

/// Writes the file's path and its error with every cause, on one line.
fn write_unreadable(out: &mut impl Write, file: &UnreadableFile) -> io::Result<()> {
    write!(out, "  {}", file.path.display())?;
    for cause in anyhow::Chain::new(&file.error) {
        write!(out, ": {cause}")?;
    }
    writeln!(out)
}
