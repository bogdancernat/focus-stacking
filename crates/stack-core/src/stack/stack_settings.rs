//! Everything that controls how a stack is stacked.

use super::blend_method::BlendMethod;
use super::focus_measure::FocusSettings;
use crate::align::Alignment;

/// The settings for stacking one stack, as the inspector edits them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StackSettings {
    /// How frames are aligned to the reference frame before blending.
    pub alignment: Alignment,
    /// How sharpness is measured, for the depth map and the weighted average.
    pub focus: FocusSettings,
    /// How the frames are blended.
    pub blend: BlendMethod,
}
