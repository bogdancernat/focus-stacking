//! Whether, and how, frames are aligned before stacking.

/// How frames are aligned to the reference frame before they are stacked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Alignment {
    /// Stack the frames as shot, e.g. to compare with an aligned stack.
    Off,
    /// Correct focus breathing, tripod bumps and handheld movement. Each frame gets
    /// a similarity (scale, rotation, shift), or a homography where it is tilted.
    #[default]
    Auto,
}
