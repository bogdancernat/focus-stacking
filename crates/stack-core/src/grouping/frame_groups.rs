//! Splits frames into focus stacks and single images, using only their metadata.

use std::cmp::Ordering;
use std::mem;
use std::time::Duration;

use super::drive_mode::{DriveMode, ShotNumber};
use super::frame::Frame;
use crate::align;
use crate::raster::Orientation;

/// Fewest frames that make a focus stack. A lone bracketed frame cannot be stacked.
const MIN_STACK_FRAMES: usize = 2;

/// Time a camera may take per bracketed shot besides its exposure: moving the focus and
/// saving the file. An estimate. Longer could join two sequences shot in quick
/// succession; shorter would split one shot slowly, e.g. on flash.
const TIME_AROUND_EXPOSURE: Duration = Duration::from_secs(2);

/// How much longer than it was the time between two frames may seem, since capture times
/// are cut to whole seconds.
const CAPTURE_TIME_RESOLUTION: Duration = Duration::from_secs(1);

/// Frames of one in-camera focus-bracketing sequence, in shot order.
#[derive(Debug, Clone, PartialEq)]
pub struct FocusStack {
    /// The frames, at least two, with rising shot numbers. A deleted frame leaves a gap in them.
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
/// A stack goes on while the shot counter rises. Over a gap, as deleted frames leave,
/// it goes on only if the missing shots account for the time that passed: else the
/// frames after it are the rest of another sequence, whose first frames are missing.
/// A non-bracketed frame ends the current stack.
pub fn group_frames(mut frames: Vec<Frame>) -> FrameGroups {
    frames.sort_by(capture_order);

    let mut groups = FrameGroups::default();
    let mut run: Vec<Frame> = Vec::new();
    for frame in frames {
        let DriveMode::FocusBracket { shot } = frame.info.drive_mode else {
            groups.close_run(mem::take(&mut run));
            groups.singles.push(frame);
            continue;
        };
        if !run
            .last()
            .is_some_and(|last| continues_run(last, &frame, shot))
        {
            groups.close_run(mem::take(&mut run));
        }
        run.push(frame);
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

/// Whether `frame`, shot number `shot`, belongs to the same bracketing sequence as
/// `last`, the bracketed frame before it.
fn continues_run(last: &Frame, frame: &Frame, shot: ShotNumber) -> bool {
    let DriveMode::FocusBracket { shot: last_shot } = last.info.drive_mode else {
        return false;
    };
    match shot.0.checked_sub(last_shot.0) {
        // The counter started over, so this is a new sequence.
        None | Some(0) => false,
        Some(1) => true,
        Some(steps) => {
            let elapsed = frame.info.capture_time.since(last.info.capture_time);
            elapsed <= longest_time_for(steps, last.info.exposure_time)
        }
    }
}

/// The longest `steps` shots of one sequence with this exposure may take.
fn longest_time_for(steps: u16, exposure: Option<Duration>) -> Duration {
    let per_shot = TIME_AROUND_EXPOSURE.saturating_add(exposure.unwrap_or_default());
    per_shot
        .saturating_mul(u32::from(steps))
        .saturating_add(CAPTURE_TIME_RESOLUTION)
}

#[cfg(test)]
mod tests;
