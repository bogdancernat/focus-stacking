//! The CPU reference stacker: per-pixel sharpness, blending and the stacking pipeline.

mod focus_measure;
mod gaussian_blur;

pub use focus_measure::{FocusMeasure, FocusSettings};
