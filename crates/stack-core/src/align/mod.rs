//! Aligning frames: the transforms between them, and estimating those transforms.

// Only the unit tests use these until similarity estimation (task 4.3).
#[cfg_attr(not(test), expect(dead_code, reason = "first used in task 4.3"))]
mod gray_image;
#[cfg_attr(not(test), expect(dead_code, reason = "first used in task 4.3"))]
mod gray_pyramid;
mod homography;
mod similarity;

pub use homography::Homography;
pub use similarity::Similarity;
