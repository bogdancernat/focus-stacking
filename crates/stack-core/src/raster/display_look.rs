//! How linear light is rendered for display: as exported, or with the camera's tones.

use crate::tone_match::ToneCurves;

/// How [`PreviewImage::from_linear`](super::PreviewImage::from_linear) renders linear light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisplayLook<'a> {
    /// The plain sRGB curve, exactly as the exported TIFF has it.
    Neutral,
    /// The tones of the camera's own rendering of the shot, for display only.
    Camera(&'a ToneCurves),
}

impl DisplayLook<'_> {
    /// Maps one linear RGB pixel (red, green, blue) to the linear light to show.
    pub(crate) fn apply(self, rgb: [f32; 3]) -> [f32; 3] {
        match self {
            Self::Neutral => rgb,
            Self::Camera(curves) => curves.apply(rgb),
        }
    }
}
