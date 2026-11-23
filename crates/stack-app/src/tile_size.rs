//! How big the viewer's grid draws its tiles, set with the toolbar's slider and
//! remembered between runs.

use std::ops::RangeInclusive;

use eframe::egui::Vec2;

/// The width of a tile's thumbnail in the viewer's grid, in points. Its height is
/// three quarters of that, as the camera's frames are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TileSize(f32);

impl TileSize {
    /// Smallest width: six tiles or so across a laptop's viewer.
    const MIN: f32 = 120.0;

    /// Largest width: past it, the 256-pixel thumbnails blur on a 2× display.
    const MAX: f32 = 288.0;

    /// The default width: four tiles or so across a laptop's viewer.
    const DEFAULT: f32 = 176.0;

    /// The widths the slider offers.
    pub const RANGE: RangeInclusive<f32> = Self::MIN..=Self::MAX;

    /// A thumbnail `width` points wide, brought into [`Self::RANGE`].
    pub fn new(width: f32) -> Self {
        if width.is_finite() {
            Self(width.clamp(Self::MIN, Self::MAX))
        } else {
            Self::default()
        }
    }

    /// The thumbnail's width, in points.
    pub fn width(self) -> f32 {
        self.0
    }

    /// The thumbnail's size, in points.
    pub fn thumbnail(self) -> Vec2 {
        Vec2::new(self.0, self.0 * 0.75)
    }

    /// Reads the size back from [`Self::to_text`]'s output, or the default if it
    /// doesn't parse.
    pub fn from_text(text: &str) -> Self {
        text.trim()
            .parse()
            .map_or_else(|_| Self::default(), Self::new)
    }

    /// The size as text, for the app's storage.
    pub fn to_text(self) -> String {
        format!("{:.0}", self.0)
    }
}

impl Default for TileSize {
    fn default() -> Self {
        Self(Self::DEFAULT)
    }
}
