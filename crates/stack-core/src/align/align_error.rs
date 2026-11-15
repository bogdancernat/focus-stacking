//! Errors from estimating the transform between two frames.

use crate::raster::ImageSize;

/// Error returned when two frames cannot be aligned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AlignError {
    /// The frames differ in size.
    #[error("the frame is {frame}, but the reference is {reference}")]
    SizeMismatch {
        /// The reference frame's size.
        reference: ImageSize,
        /// The other frame's size.
        frame: ImageSize,
    },
    /// The transform moved the frame almost entirely off the reference.
    #[error("the frames barely overlap at pyramid level {level}")]
    NoOverlap {
        /// The pyramid level, 0 being full size.
        level: usize,
    },
    /// The frames' contents don't match, so refining would make the fit worse.
    #[error("the frames look unrelated at pyramid level {level}")]
    Uncorrelated {
        /// The pyramid level, 0 being full size.
        level: usize,
    },
    /// The frames have too little texture to pin down a transform, e.g. a flat area.
    #[error("the frames have too little detail to align at pyramid level {level}")]
    Featureless {
        /// The pyramid level, 0 being full size.
        level: usize,
    },
    /// The estimate ran away to an implausible scale.
    #[error("alignment diverged at pyramid level {level}")]
    Diverged {
        /// The pyramid level, 0 being full size.
        level: usize,
    },
}
