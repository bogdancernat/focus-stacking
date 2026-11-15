//! Aligning frames: the transforms between them, and estimating those transforms.

mod align_error;
// Only the unit tests use these until alignment joins the pipeline (task 4.5).
#[cfg_attr(not(test), expect(dead_code, reason = "first used in task 4.5"))]
mod ecc_sums;
#[cfg_attr(not(test), expect(dead_code, reason = "first used in task 4.5"))]
mod gray_image;
#[cfg_attr(not(test), expect(dead_code, reason = "first used in task 4.5"))]
mod gray_pyramid;
mod homography;
mod similarity;
#[cfg_attr(not(test), expect(dead_code, reason = "first used in task 4.5"))]
mod similarity_estimation;

pub use align_error::AlignError;
pub use homography::Homography;
pub use similarity::Similarity;
