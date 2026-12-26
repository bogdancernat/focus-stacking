//! Blends frames one at a time into a weighted average, keeping only running sums in memory.

use rayon::iter::{
    IndexedParallelIterator, IntoParallelIterator, IntoParallelRefIterator,
    IntoParallelRefMutIterator, ParallelIterator,
};
use rayon::slice::{ParallelSlice, ParallelSliceMut};

use super::depth_map::DepthMap;
use super::frame_placements::FramePlacements;
use crate::raster::{ImageSize, LinearImage};

/// Added to every weight, so a pixel where every frame scores zero (a flat or clipped
/// area) gets the plain average of all frames instead of dividing by zero.
/// Far below any real sharpness, so it changes nothing elsewhere.
pub(crate) const WEIGHT_FLOOR: f32 = 1e-30;

/// Number of color values per pixel that are blended: red, green, blue.
const COLOR_CHANNELS: usize = 3;

/// Alpha of every output pixel: [`LinearImage`] keeps alpha unused, at 1.0.
const OPAQUE: f32 = 1.0;

/// Error returned when a frame cannot be added, or there is nothing to finish.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AccumulateError {
    /// The frame's size differs from the stack's.
    #[error("the frame is {actual}, but the stack is {expected}")]
    SizeMismatch {
        /// The stack's size.
        expected: ImageSize,
        /// The frame's size.
        actual: ImageSize,
    },
    /// There is not exactly one weight per pixel.
    #[error("got {actual} weights for {expected} pixels")]
    WeightCount {
        /// Pixels per frame.
        expected: usize,
        /// Weights given.
        actual: usize,
    },
    /// The depth map cannot number this many frames.
    #[error("cannot stack more than {max} frames")]
    TooManyFrames {
        /// The most frames a stack can hold.
        max: usize,
    },
    /// `finish` was called before any frame was added.
    #[error("no frames were added")]
    NoFrames,
}

/// The result of stacking: the blended image and where each frame was sharpest.
#[derive(Debug)]
pub struct StackOutput {
    /// The weighted average of all frames, in linear light.
    pub image: LinearImage,
    /// The index of the sharpest frame at each pixel.
    pub depth: DepthMap,
    /// How each frame lines up with the image. `None` from the CPU reference, which
    /// doesn't work it out.
    pub placements: Option<FramePlacements>,
}

/// Running per-pixel totals besides the weighted color sum.
#[derive(Debug, Clone, Copy, Default)]
struct PixelTotals {
    weight: f32,
    max_weight: f32,
    sharpest: u16,
}

/// Blends frames one at a time: each pixel's color is the average of its frames' colors,
/// weighted by their sharpness there. Memory stays the same however many frames are added.
pub struct Accumulator {
    /// Σ weight × color per pixel; normalized in place by [`Accumulator::finish`].
    weighted_sum: LinearImage,
    totals: Vec<PixelTotals>,
    frame_count: u16,
}

impl Accumulator {
    /// Creates an empty accumulator for frames of `size`.
    pub fn new(size: ImageSize) -> Self {
        Self {
            weighted_sum: LinearImage::zeroed(size),
            totals: vec![PixelTotals::default(); size.pixel_count()],
            frame_count: 0,
        }
    }

    /// Adds `frame`, weighting each pixel by the matching entry of `weights`,
    /// such as the frame's sharpness. Negative and NaN weights count as zero.
    ///
    /// # Errors
    ///
    /// Returns [`AccumulateError`] when the frame's size or the number of weights
    /// doesn't match, or the stack already holds the most frames it can.
    pub fn add(&mut self, frame: &LinearImage, weights: &[f32]) -> Result<(), AccumulateError> {
        self.check_frame(frame, weights)?;
        let index = self.frame_count;
        self.weighted_sum
            .pixels_mut()
            .par_chunks_exact_mut(LinearImage::CHANNELS)
            .zip(self.totals.par_iter_mut())
            .zip(frame.pixels().par_chunks_exact(LinearImage::CHANNELS))
            .zip(weights.par_iter())
            .for_each(|(((sum, totals), color), &weight)| {
                // `max` also turns NaN into zero.
                let weight = weight.max(0.0) + WEIGHT_FLOOR;
                for (sum, value) in sum.iter_mut().zip(color).take(COLOR_CHANNELS) {
                    *sum += weight * value;
                }
                totals.weight += weight;
                if weight > totals.max_weight {
                    totals.max_weight = weight;
                    totals.sharpest = index;
                }
            });
        self.frame_count += 1;
        Ok(())
    }

    /// Divides each pixel's color sum by its total weight, giving the stacked image.
    ///
    /// # Errors
    ///
    /// Returns [`AccumulateError::NoFrames`] if no frame was added.
    pub fn finish(self) -> Result<StackOutput, AccumulateError> {
        if self.frame_count == 0 {
            return Err(AccumulateError::NoFrames);
        }
        let mut image = self.weighted_sum;
        image
            .pixels_mut()
            .par_chunks_exact_mut(LinearImage::CHANNELS)
            .zip(self.totals.par_iter())
            .for_each(|(pixel, totals)| {
                pixel[..COLOR_CHANNELS]
                    .iter_mut()
                    .for_each(|value| *value /= totals.weight);
                pixel[COLOR_CHANNELS] = OPAQUE;
            });
        let sharpest = self
            .totals
            .into_par_iter()
            .map(|totals| totals.sharpest)
            .collect();
        let depth = DepthMap::new(image.size(), usize::from(self.frame_count), sharpest);
        Ok(StackOutput {
            image,
            depth,
            placements: None,
        })
    }

    fn check_frame(&self, frame: &LinearImage, weights: &[f32]) -> Result<(), AccumulateError> {
        let expected = self.weighted_sum.size();
        if frame.size() != expected {
            return Err(AccumulateError::SizeMismatch {
                expected,
                actual: frame.size(),
            });
        }
        if weights.len() != expected.pixel_count() {
            return Err(AccumulateError::WeightCount {
                expected: expected.pixel_count(),
                actual: weights.len(),
            });
        }
        if self.frame_count == u16::MAX {
            return Err(AccumulateError::TooManyFrames {
                max: usize::from(u16::MAX),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
