//! Everything that controls how a stack is stacked.

use super::focus_measure::FocusSettings;
use super::smoothing::Smoothing;
use crate::align::Alignment;

/// The settings for stacking one stack, as the inspector edits them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StackSettings {
    /// How frames are aligned to the reference frame before blending.
    pub alignment: Alignment,
    /// How sharpness is measured, for the depth map.
    pub focus: FocusSettings,
    /// How much pyramid fusion averages the finest detail where frames are alike.
    pub smoothing: Smoothing,
}
