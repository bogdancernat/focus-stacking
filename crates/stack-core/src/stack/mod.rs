//! The CPU reference stacker: per-pixel sharpness, blending and the stacking pipeline.

mod accumulator;
mod decode_queue;
mod depth_map;
mod focus_guide;
mod focus_measure;
mod frame_placements;
mod frame_shares;
mod gaussian_blur;
mod pipeline;
mod scalar_map;
mod smoothing;
mod stack_settings;

pub(crate) use accumulator::WEIGHT_FLOOR;
pub use accumulator::{AccumulateError, Accumulator, StackOutput};
pub(crate) use decode_queue::{DecodeQueue, DecodedFrame};
pub use depth_map::DepthMap;
pub(crate) use focus_guide::{FocusGuide, FocusSample};
pub use focus_measure::{FocusMeasure, FocusSettings};
pub(crate) use frame_placements::FramePlacement;
pub use frame_placements::FramePlacements;
pub use frame_shares::FrameShares;
pub(crate) use gaussian_blur::GaussianKernel;
pub use pipeline::{StackError, stack_frames};
pub use smoothing::Smoothing;
pub use stack_settings::StackSettings;
