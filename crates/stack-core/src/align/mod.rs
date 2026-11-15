//! Aligning frames: the transforms between them, and estimating those transforms.

mod align_error;
mod alignment;
mod common_area;
mod ecc_sums;
// Handheld alignment uses it from task 4.9 on.
#[expect(dead_code, reason = "first used in task 4.9")]
mod features;
mod gray_image;
mod gray_pyramid;
mod homography;
mod middle_out;
mod similarity;
mod similarity_estimation;
mod stack_aligner;

pub use align_error::AlignError;
pub use alignment::Alignment;
pub use homography::Homography;
pub(crate) use middle_out::middle_out_order;
pub use similarity::Similarity;
pub(crate) use stack_aligner::StackAligner;
