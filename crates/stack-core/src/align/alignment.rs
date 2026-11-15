//! Whether, and how, frames are aligned before stacking.

/// How frames are aligned to the reference frame before they are stacked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Alignment {
    /// Stack the frames as shot, e.g. to compare with an aligned stack.
    Off,
    /// Correct scale, rotation and shift: focus breathing and small tripod bumps.
    #[default]
    Similarity,
}
