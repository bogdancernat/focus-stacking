//! An image rendered for the viewer in each look it can show: as exported, and with
//! the camera's tones.

use stack_core::{DisplayLook, LinearImage, Orientation, PreviewImage, ToneCurves};

/// An image rendered in the looks the viewer can show.
pub struct LookPreviews {
    /// Without the camera look: a decoded image as it will be exported, or a preview
    /// that has only one look, such as the camera's embedded JPEG.
    pub base: PreviewImage,
    /// With the camera's tones, when they could be matched.
    pub camera: Option<PreviewImage>,
}

impl LookPreviews {
    /// Just `preview`, with no camera look.
    pub fn single(preview: PreviewImage) -> Self {
        Self {
            base: preview,
            camera: None,
        }
    }

    /// Renders `linear` as it will be exported and, given `curves`, with the camera's
    /// tones. Each rendering is shrunk to fit within `max_edge` × `max_edge` pixels and
    /// turned upright by `orientation`, how the camera was held.
    ///
    /// Slow for a full-size image: call it off the UI thread.
    pub fn render(
        linear: &LinearImage,
        curves: Option<&ToneCurves>,
        max_edge: u32,
        orientation: Orientation,
    ) -> Self {
        let render = |look| {
            // Shrunk first, so turning moves fewer pixels.
            PreviewImage::from_linear(linear, look)
                .into_thumbnail(max_edge)
                .upright(orientation)
        };
        Self {
            base: render(DisplayLook::Neutral),
            camera: curves.map(|curves| render(DisplayLook::Camera(curves))),
        }
    }
}
