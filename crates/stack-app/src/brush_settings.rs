//! The retouching brush as the user set it: what it does, its size and its softness.

use std::ops::RangeInclusive;

use stack_core::Brush;

/// Smallest and largest radius, in screen points. The largest covers about 400 pixels of
/// a 20 MP result fitted to a window; painting much wider than that stops being smooth.
pub const RADIUS_RANGE: RangeInclusive<f32> = 3.0..=80.0;

/// The smallest radius in pixels of the result, however far it is zoomed in: a smaller
/// brush could fall between the middles of its pixels and paint nothing.
const MIN_IMAGE_RADIUS: f32 = 1.5;

/// One press of a size key changes the radius by this factor.
const RADIUS_STEP: f32 = 1.2;

/// The radius to start with, in screen points: large enough to see the frame inside.
const DEFAULT_RADIUS: f32 = 20.0;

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
    /// Distance from the centre to the edge, in screen points, so the brush keeps its
    /// size on screen and zooming in paints finer.
    pub radius: f32,
    /// How much of the radius fades out, as [`Brush::softness`].
    pub softness: f32,
}

impl Default for BrushSettings {
    fn default() -> Self {
        Self {
            tool: BrushTool::Paint,
            radius: DEFAULT_RADIUS,
            softness: DEFAULT_SOFTNESS,
        }
    }
}

impl BrushSettings {
    /// The brush in pixels of an image drawn with `points_per_pixel` screen points per
    /// image pixel.
    pub fn on_image(&self, points_per_pixel: f32) -> Brush {
        Brush {
            radius: (self.radius / points_per_pixel).max(MIN_IMAGE_RADIUS),
            softness: self.softness,
        }
    }

    /// One step larger.
    pub fn grow(&mut self) {
        self.set_radius(self.radius * RADIUS_STEP);
    }

    /// One step smaller.
    pub fn shrink(&mut self) {
        self.set_radius(self.radius / RADIUS_STEP);
    }

    fn set_radius(&mut self, radius: f32) {
        self.radius = radius.clamp(*RADIUS_RANGE.start(), *RADIUS_RANGE.end());
    }
}
