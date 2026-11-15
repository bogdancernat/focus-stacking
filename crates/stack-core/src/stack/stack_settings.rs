//! Everything that controls how a stack is stacked.

use super::focus_measure::FocusSettings;
use crate::align::Alignment;

/// The settings for stacking one stack, as the inspector edits them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StackSettings {
    /// How frames are aligned to the reference frame before blending.
    pub alignment: Alignment,
    /// How sharpness is measured and turned into blending weights.
    pub focus: FocusSettings,
}
