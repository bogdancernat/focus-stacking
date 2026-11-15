//! Aligning frames: the transforms between them, and estimating those transforms.

mod align_error;
mod alignment;
mod common_area;
mod ecc_sums;
// Tests use only its match type, so some of it is unused even then.
#[expect(dead_code, reason = "first used in task 4.9")]
mod features;
mod gray_image;
mod gray_pyramid;
mod homography;
mod homography_estimation;
// Only the unit tests use these until handheld alignment (task 4.9).
#[cfg_attr(not(test), expect(dead_code, reason = "first used in task 4.9"))]
mod homography_fit;
mod middle_out;
mod motion;
#[cfg_attr(not(test), expect(dead_code, reason = "first used in task 4.9"))]
mod ransac;
mod similarity;
mod similarity_estimation;
mod stack_aligner;

pub use align_error::AlignError;
pub use alignment::Alignment;
pub use homography::Homography;
pub(crate) use middle_out::middle_out_order;
pub(crate) use motion::Motion;
pub use similarity::Similarity;
pub(crate) use stack_aligner::StackAligner;
