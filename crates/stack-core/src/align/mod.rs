//! Aligning frames: the transforms between them, and estimating those transforms.

mod align_error;
mod alignment;
mod common_area;
mod ecc_sums;
mod features;
mod gray_image;
mod gray_pyramid;
mod homography;
mod homography_estimation;
mod homography_fit;
mod middle_out;
mod motion;
mod ransac;
mod similarity;
mod similarity_estimation;
mod stack_aligner;

pub use align_error::AlignError;
pub use alignment::Alignment;
pub use homography::Homography;
pub(crate) use middle_out::{middle_out_order, reference_index};
pub(crate) use motion::Motion;
pub use similarity::Similarity;
pub(crate) use stack_aligner::StackAligner;
