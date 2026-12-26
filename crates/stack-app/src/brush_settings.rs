//! The retouching brush as the user set it: what it does, its size and its softness.

use std::ops::RangeInclusive;

use stack_core::Brush;

/// Smallest and largest radius, in pixels of the result: from a dust speck to a whole
/// pearl in a 20 MP close-up. Painting stays smooth up to there.
pub const RADIUS_RANGE: RangeInclusive<f32> = 2.0..=400.0;

/// One press of a size key changes the radius by this factor.
const RADIUS_STEP: f32 = 1.2;

/// The radius to start with: about the width of a chain link in a 20 MP close-up.
const DEFAULT_RADIUS: f32 = 30.0;

/// The softness to start with: soft enough to hide where a stroke ends.
const DEFAULT_SOFTNESS: f32 = 0.5;

/// What painting does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrushTool {
    /// Copies pixels from the source frame.
    Paint,
    /// Brings the stacked result back.
    Erase,
}

/// The brush as the user set it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrushSettings {
    pub tool: BrushTool,
    pub brush: Brush,
}

impl Default for BrushSettings {
    fn default() -> Self {
        Self {
            tool: BrushTool::Paint,
            brush: Brush {
                radius: DEFAULT_RADIUS,
                softness: DEFAULT_SOFTNESS,
            },
        }
    }
}

impl BrushSettings {
    /// One step larger.
    pub fn grow(&mut self) {
        self.set_radius(self.brush.radius * RADIUS_STEP);
    }

    /// One step smaller.
    pub fn shrink(&mut self) {
        self.set_radius(self.brush.radius / RADIUS_STEP);
    }

    fn set_radius(&mut self, radius: f32) {
        self.brush.radius = radius.clamp(*RADIUS_RANGE.start(), *RADIUS_RANGE.end());
    }
}
