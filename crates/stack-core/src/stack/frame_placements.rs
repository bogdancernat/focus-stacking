//! How each frame of a finished stack lines up with the result, so one frame can be
//! matched to it again later without aligning the whole stack.

use crate::align::Homography;
use crate::raster::PixelRect;

/// How every stacked frame lines up with the result.
#[derive(Debug, Clone, PartialEq)]
pub struct FramePlacements {
    /// The part of the reference frame that the result shows.
    pub(crate) crop: PixelRect,
    /// One per stacked frame, in the order the depth map numbers them.
    pub(crate) frames: Vec<FramePlacement>,
}

/// How one frame lines up with the result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FramePlacement {
    /// Maps points of the uncropped reference frame to this frame. The identity when
    /// the stack wasn't aligned.
    pub(crate) reference_to_frame: Homography,
    /// Scales the frame's linear light to the result's brightness.
    pub(crate) brightness: f32,
}

impl FramePlacements {
    /// Number of stacked frames.
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }
}
