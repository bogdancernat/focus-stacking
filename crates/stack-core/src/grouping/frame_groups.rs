//! Splits frames into focus stacks and single images, using only their metadata.

use std::cmp::Ordering;
use std::mem;

use super::drive_mode::{DriveMode, ShotNumber};
use super::frame::Frame;
use crate::align;
use crate::raster::Orientation;

/// Fewest frames that make a focus stack. A lone bracketed frame cannot be stacked.
const MIN_STACK_FRAMES: usize = 2;

/// Consecutive frames of one in-camera focus-bracketing sequence, in shot order.
#[derive(Debug, Clone, PartialEq)]
pub struct FocusStack {
    /// The frames, at least two, with consecutive shot numbers.
    pub frames: Vec<Frame>,
}

impl FocusStack {
    /// Shot number of the first frame. Above 1, earlier frames of the sequence are missing.
    pub fn first_shot(&self) -> Option<ShotNumber> {
        match self.frames.first()?.info.drive_mode {
            DriveMode::FocusBracket { shot } => Some(shot),
            DriveMode::Single | DriveMode::Other => None,
        }
    }

    /// The frame the others are aligned to: the middle one. Its capture settings
    /// stand for the stack's, e.g. in an exported result's metadata.
    pub fn reference_frame(&self) -> Option<&Frame> {
        self.frames.get(align::reference_index(self.frames.len()))
    }

    /// How the camera was held for the stack, from its reference frame: how to turn
    /// its result to show it upright.
    pub fn orientation(&self) -> Orientation {
        self.reference_frame()
            .map_or(Orientation::Upright, |frame| frame.info.orientation)
    }
}

/// The frames of a folder, split into focus stacks and single images.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FrameGroups {
    /// Focus stacks, in capture order.
    pub stacks: Vec<FocusStack>,
    /// Frames that cannot be stacked, in capture order: single shots, other
    /// drive modes, and bracketed frames left without a neighbour.
    pub singles: Vec<Frame>,
}

/// Groups frames into focus stacks and single images (`PLAN.md` §5).
///
/// Frames are sorted by capture time, then file name, so the camera's file
/// counter wrapping around (`9999` to `0001`) does not break a stack.
/// A stack starts at shot 1 or wherever the shot counter jumps, so a deleted
/// frame splits its stack in two. A non-bracketed frame ends the current stack.
pub fn group_frames(mut frames: Vec<Frame>) -> FrameGroups {
    frames.sort_by(capture_order);

    let mut groups = FrameGroups::default();
    let mut run: Vec<Frame> = Vec::new();
    let mut previous_shot: Option<ShotNumber> = None;
    for frame in frames {
        let DriveMode::FocusBracket { shot } = frame.info.drive_mode else {
            groups.close_run(mem::take(&mut run));
            previous_shot = None;
            groups.singles.push(frame);
            continue;
        };
        if !continues_run(previous_shot, shot) {
            groups.close_run(mem::take(&mut run));
        }
        run.push(frame);
        previous_shot = Some(shot);
    }
    groups.close_run(run);
    groups
}

impl FrameGroups {
    /// Files a finished run of bracketed frames as a stack, or as singles if it is too short.
    fn close_run(&mut self, run: Vec<Frame>) {
        if run.len() >= MIN_STACK_FRAMES {
            self.stacks.push(FocusStack { frames: run });
        } else {
            self.singles.extend(run);
        }
    }
}

/// Orders frames by capture time, then by path, since timestamps only have 1-second resolution.
fn capture_order(a: &Frame, b: &Frame) -> Ordering {
    a.info
        .capture_time
        .cmp(&b.info.capture_time)
        .then_with(|| a.path.cmp(&b.path))
}

/// Whether `shot` directly follows `previous` in the same bracketing sequence.
fn continues_run(previous: Option<ShotNumber>, shot: ShotNumber) -> bool {
    let Some(ShotNumber(previous)) = previous else {
        return false;
    };
    shot.0 != 1 && previous.checked_add(1) == Some(shot.0)
}

#[cfg(test)]
mod tests;
