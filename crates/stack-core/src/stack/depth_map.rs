//! Which frame was sharpest at each pixel: a coarse map of the scene's depth.

use std::fmt;

use crate::raster::{ImageSize, PixelRect, crop_in_place};

/// For each pixel, the index of the frame that was sharpest there.
///
/// Frames are focused front to back, so the index stands in for depth.
pub struct DepthMap {
    size: ImageSize,
    frame_count: usize,
    sharpest: Vec<u16>,
}

impl DepthMap {
    pub(crate) fn new(size: ImageSize, frame_count: usize, sharpest: Vec<u16>) -> Self {
        Self {
            size,
            frame_count,
            sharpest,
        }
    }

    /// The indices inside `rect`, in this map's buffer.
    ///
    /// # Panics
    ///
    /// Panics if `rect` doesn't fit inside the map.
    pub(crate) fn cropped(mut self, rect: PixelRect) -> Self {
        crop_in_place(&mut self.sharpest, self.size, rect, 1);
        Self {
            size: rect.size,
            ..self
        }
    }

    /// Width and height in pixels.
    pub fn size(&self) -> ImageSize {
        self.size
    }

    /// Number of frames that were stacked. Every index is below it.
    pub fn frame_count(&self) -> usize {
        self.frame_count
    }

    /// The sharpest frame's index for each pixel, row by row from the top-left.
    pub fn sharpest_frames(&self) -> &[u16] {
        &self.sharpest
    }
}

// Hand-written so debug output never dumps millions of indices.
impl fmt::Debug for DepthMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DepthMap")
            .field("size", &self.size)
            .field("frame_count", &self.frame_count)
            .finish_non_exhaustive()
    }
}
