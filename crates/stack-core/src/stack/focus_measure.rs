//! Per-pixel sharpness of a frame: how in focus each pixel is.

use std::time::Instant;

use rayon::iter::{IndexedParallelIterator, IntoParallelRefMutIterator, ParallelIterator};
use rayon::slice::{ParallelSlice, ParallelSliceMut};

use super::gaussian_blur::GaussianKernel;
use crate::raster::{LinearImage, luminance};

/// Default blur, in pixels: the "Blur 3" of the inspector mockup (`PLAN.md` §7), which
/// gives the depth map smooth transitions between frames.
const DEFAULT_BLUR_SIGMA: f32 = 3.0;

/// Default sharpness power. Squaring keeps sensor noise in out-of-focus frames
/// from softening the result, while still averaging away noise in flat areas.
const DEFAULT_SHARPNESS_POWER: f32 = 2.0;

/// Range the sharpness power is clamped to. Below 1, blurry frames gain weight;
/// above 8, nothing visibly changes, and large sharpness values overflow `f32`.
const SHARPNESS_POWER_RANGE: (f32, f32) = (1.0, 8.0);

/// Settings for measuring sharpness.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FocusSettings {
    /// Standard deviation, in pixels, of the Gaussian blur that smooths the sharpness
    /// map behind the depth map.
    ///
    /// Larger values give smoother transitions between frames and less noise in the
    /// depth map, and in the CPU reference's blend, wider halos around edges.
    /// `0.0` turns the blur off.
    pub blur_sigma: f32,
    /// Sharpness is raised to this power, from 1 to 8, before it weights the CPU
    /// reference's blend.
    ///
    /// Higher values let the sharpest frame dominate each pixel, giving crisper
    /// detail but less noise averaging. `1.0` is a plain sharpness-weighted average.
    pub sharpness_power: f32,
}

impl FocusSettings {
    /// [`FocusSettings::sharpness_power`] clamped to 1–8, with NaN treated as 1.
    pub(crate) fn clamped_sharpness_power(&self) -> f32 {
        let (min_power, max_power) = SHARPNESS_POWER_RANGE;
        if self.sharpness_power.is_nan() {
            min_power
        } else {
            self.sharpness_power.clamp(min_power, max_power)
        }
    }
}

impl Default for FocusSettings {
    fn default() -> Self {
        Self {
            blur_sigma: DEFAULT_BLUR_SIGMA,
            sharpness_power: DEFAULT_SHARPNESS_POWER,
        }
    }
}

/// Measures the sharpness of every pixel of a frame, reusing its buffers from frame to frame.
pub struct FocusMeasure {
    blur: GaussianKernel,
    /// [`FocusSettings::sharpness_power`], clamped to its valid range.
    power: f32,
    /// Holds the luminance, then the Laplacian blurred along rows.
    scratch: Vec<f32>,
    /// Holds the Laplacian, then the final sharpness.
    sharpness: Vec<f32>,
}

impl FocusMeasure {
    /// Creates a measure with `settings`. Buffers are allocated on the first frame.
    pub fn new(settings: &FocusSettings) -> Self {
        Self {
            blur: GaussianKernel::new(settings.blur_sigma),
            power: settings.clamped_sharpness_power(),
            scratch: Vec::new(),
            sharpness: Vec::new(),
        }
    }

    /// Computes the sharpness of every pixel of `image`, row by row from the top-left.
    ///
    /// Sharpness is the absolute Laplacian of the luminance, smoothed by a Gaussian blur,
    /// then raised to [`FocusSettings::sharpness_power`]. Higher means more in focus.
    /// Values compare the same pixel across frames of one scene; they are not meaningful
    /// across pixels. The slice is valid until the next call.
    pub fn measure(&mut self, image: &LinearImage) -> &[f32] {
        let started = Instant::now();
        let size = image.size();
        let width = size.row_len();
        self.scratch.resize(size.pixel_count(), 0.0);
        self.sharpness.resize(size.pixel_count(), 0.0);
        // Rows of zero pixels cannot be split into chunks, and there is nothing to measure.
        if width == 0 {
            return &self.sharpness;
        }

        write_luminance(image.pixels(), &mut self.scratch);
        abs_laplacian(&self.scratch, &mut self.sharpness, width);
        self.blur
            .blur_rows(&self.sharpness, &mut self.scratch, width);
        self.blur
            .blur_columns(&self.scratch, &mut self.sharpness, width);
        if self.power != 1.0 {
            let power = self.power;
            self.sharpness
                .par_iter_mut()
                .for_each(|value| *value = value.powf(power));
        }

        tracing::debug!("measured focus of {size} in {:.0?}", started.elapsed());
        &self.sharpness
    }
}

/// Writes the luminance of each RGBA pixel of `rgba` into `luma`.
fn write_luminance(rgba: &[f32], luma: &mut [f32]) {
    luma.par_iter_mut()
        .zip(rgba.par_chunks_exact(LinearImage::CHANNELS))
        .for_each(|(luma, pixel)| {
            *luma = luminance(pixel);
        });
}

/// Writes the absolute 4-neighbour Laplacian of `luma` into `target`.
/// Pixels past the edge repeat the edge pixel.
fn abs_laplacian(luma: &[f32], target: &mut [f32], width: usize) {
    let height = luma.len() / width;
    let row = |y: usize| &luma[y * width..][..width];
    target
        .par_chunks_exact_mut(width)
        .enumerate()
        .for_each(|(y, target_row)| {
            let above = row(y.saturating_sub(1));
            let centre = row(y);
            let below = row((y + 1).min(height - 1));
            for (x, target) in target_row.iter_mut().enumerate() {
                let left = centre[x.saturating_sub(1)];
                let right = centre[(x + 1).min(width - 1)];
                let laplacian = above[x] + below[x] + left + right - 4.0 * centre[x];
                *target = laplacian.abs();
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::ImageSize;

    /// A 16 × 8 grey image, dark on the left half and bright on the right.
    fn vertical_edge() -> LinearImage {
        let pixels = (0..8)
            .flat_map(|_| 0..16)
            .flat_map(|x| {
                let value = if x < 8 { 0.1 } else { 0.9 };
                [value, value, value, 1.0]
            })
            .collect();
        LinearImage::from_pixels(ImageSize::new(16, 8), pixels).unwrap()
    }

    #[test]
    fn sharp_edge_scores_higher_than_flat_area() {
        let mut measure = FocusMeasure::new(&FocusSettings {
            blur_sigma: 1.0,
            ..Default::default()
        });
        let sharpness = measure.measure(&vertical_edge());
        let at = |x: usize, y: usize| sharpness[y * 16 + x];

        let edge = at(8, 4);
        let flat = at(1, 4);
        assert!(edge > 0.1, "edge scored {edge}");
        assert!(edge > 100.0 * flat, "edge scored {edge}, flat area {flat}");
    }
}
