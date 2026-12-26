//! Which frame was sharpest at each pixel: a coarse map of the scene's depth.

use std::fmt;

use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
use rayon::slice::ParallelSliceMut;

use crate::raster::{ImageSize, PixelRect, PreviewImage, crop_in_place};

/// Brightness of the first (nearest) frame. Later frames get darker, down to 0.
const NEAREST_BRIGHTNESS: u32 = 255;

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

    /// The index of the frame sharpest at the point (`x`, `y`), measured in pixels from
    /// the top-left corner, or `None` outside the map.
    pub fn sharpest_at(&self, x: f32, y: f32) -> Option<usize> {
        let inside = (0.0..self.size.width as f32).contains(&x)
            && (0.0..self.size.height as f32).contains(&y);
        let index = y as usize * self.size.row_len() + x as usize;
        let sharpest = self.sharpest.get(index).filter(|_| inside)?;
        Some(usize::from(*sharpest))
    }

    /// The sharpest frame's index for each pixel, row by row from the top-left.
    pub fn sharpest_frames(&self) -> &[u16] {
        &self.sharpest
    }
}

impl DepthMap {
    /// One gray level per pixel, row by row: the first frame, focused nearest, is
    /// white and the last is black, evenly spaced between.
    pub fn gray_levels(&self) -> Vec<u8> {
        let last_index = self.last_index();
        self.sharpest
            .par_iter()
            .map(|&index| brightness(index, last_index))
            .collect()
    }

    /// The map as an image for display, in the gray levels of [`DepthMap::gray_levels`].
    pub fn to_preview(&self) -> PreviewImage {
        let last_index = self.last_index();
        let mut pixels = vec![0; self.sharpest.len() * PreviewImage::CHANNELS];
        pixels
            .par_chunks_exact_mut(PreviewImage::CHANNELS)
            .zip(self.sharpest.par_iter())
            .for_each(|(pixel, &index)| {
                let level = brightness(index, last_index);
                pixel.copy_from_slice(&[level, level, level, u8::MAX]);
            });
        PreviewImage::from_pixels(self.size, pixels)
            .expect("the buffer holds one RGBA pixel per depth index")
    }

    /// The highest frame index, at least 1 so a single-frame stack doesn't divide by zero.
    fn last_index(&self) -> u32 {
        u32::try_from(self.frame_count.saturating_sub(1))
            .unwrap_or(u32::MAX)
            .max(1)
    }
}

/// Maps frame `index` of `0..=last_index` to a gray level, nearest brightest.
fn brightness(index: u16, last_index: u32) -> u8 {
    let darkening = u32::from(index).min(last_index) * NEAREST_BRIGHTNESS / last_index;
    // In 0..=255, since `darkening` is at most `NEAREST_BRIGHTNESS`.
    u8::try_from(NEAREST_BRIGHTNESS - darkening).unwrap_or(0)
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
