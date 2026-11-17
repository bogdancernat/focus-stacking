//! The CPU reference stacker: per-pixel sharpness, blending and the stacking pipeline.

mod accumulator;
mod blend_method;
mod decode_queue;
mod depth_map;
mod focus_measure;
mod frame_shares;
mod gaussian_blur;
mod pipeline;
mod stack_settings;

pub(crate) use accumulator::WEIGHT_FLOOR;
pub use accumulator::{AccumulateError, Accumulator, StackOutput};
pub use blend_method::BlendMethod;
pub(crate) use decode_queue::{DecodeQueue, DecodedFrame};
pub use depth_map::DepthMap;
pub use focus_measure::{FocusMeasure, FocusSettings};
pub use frame_shares::FrameShares;
pub(crate) use gaussian_blur::GaussianKernel;
pub use pipeline::{StackError, stack_frames};
pub use stack_settings::StackSettings;
