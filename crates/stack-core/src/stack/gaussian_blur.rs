//! A separable Gaussian blur for single-channel `f32` images, run on rayon's thread pool.

use rayon::iter::{IndexedParallelIterator, ParallelIterator};
use rayon::slice::{ParallelSlice, ParallelSliceMut};

/// The kernel reaches this many standard deviations each side of its centre,
/// which covers 99.7 % of the Gaussian's area.
const RADIUS_IN_SIGMAS: f32 = 3.0;

/// Largest standard deviation accepted, in pixels. Larger values are clamped,
/// so a bad setting cannot make the kernel huge.
const MAX_SIGMA: f32 = 64.0;

/// Normalized weights of a 1-D Gaussian, applied once along rows and once along columns.
pub(crate) struct GaussianKernel {
    /// `2 × radius + 1` weights that sum to 1, centre in the middle.
    weights: Vec<f32>,
}

impl GaussianKernel {
    /// A kernel with standard deviation `sigma` in pixels.
    ///
    /// A `sigma` of zero, below zero, or NaN gives a kernel that leaves images unchanged.
    pub(crate) fn new(sigma: f32) -> Self {
        if sigma.is_nan() || sigma <= 0.0 {
            return Self { weights: vec![1.0] };
        }
        let sigma = sigma.min(MAX_SIGMA);
        let radius = (sigma * RADIUS_IN_SIGMAS).ceil() as usize;
        let falloff = |offset: f32| (-offset * offset / (2.0 * sigma * sigma)).exp();
        let mut weights: Vec<f32> = (0..=2 * radius)
            .map(|index| falloff(index as f32 - radius as f32))
            .collect();
        let total: f32 = weights.iter().sum();
        weights.iter_mut().for_each(|weight| *weight /= total);
        Self { weights }
    }

    /// The `2 × radius + 1` weights, centre in the middle, for uploading to the GPU.
    pub(crate) fn weights(&self) -> &[f32] {
        &self.weights
    }

    fn radius(&self) -> usize {
        self.weights.len() / 2
    }

    /// Blurs each row of `source` into `target`. Both hold rows of `width` values.
    /// Pixels past the edge repeat the edge pixel.
    pub(crate) fn blur_rows(&self, source: &[f32], target: &mut [f32], width: usize) {
        let radius = self.radius();
        target
            .par_chunks_exact_mut(width)
            .zip(source.par_chunks_exact(width))
            .for_each(|(target_row, source_row)| {
                for (x, target) in target_row.iter_mut().enumerate() {
                    *target = self
                        .weights
                        .iter()
                        .enumerate()
                        .map(|(index, weight)| {
                            let source_x = (x + index).saturating_sub(radius).min(width - 1);
                            weight * source_row[source_x]
                        })
                        .sum();
                }
            });
    }

    /// Blurs each column of `source` into `target`. Both hold rows of `width` values.
    /// Pixels past the edge repeat the edge pixel.
    pub(crate) fn blur_columns(&self, source: &[f32], target: &mut [f32], width: usize) {
        let radius = self.radius();
        let height = source.len() / width;
        // Adding whole weighted rows, rather than walking down each column, keeps memory access sequential.
        target
            .par_chunks_exact_mut(width)
            .enumerate()
            .for_each(|(y, target_row)| {
                target_row.fill(0.0);
                for (index, weight) in self.weights.iter().enumerate() {
                    let source_y = (y + index).saturating_sub(radius).min(height - 1);
                    let source_row = &source[source_y * width..][..width];
                    for (target, value) in target_row.iter_mut().zip(source_row) {
                        *target += weight * value;
                    }
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_is_normalized_and_symmetric() {
        let kernel = GaussianKernel::new(2.0);
        assert_eq!(kernel.weights.len(), 13);
        let total: f32 = kernel.weights.iter().sum();
        assert!((total - 1.0).abs() < 1e-6, "weights sum to {total}");
        let reversed: Vec<f32> = kernel.weights.iter().rev().copied().collect();
        assert_eq!(kernel.weights, reversed);
    }

    #[test]
    fn invalid_sigma_leaves_image_unchanged() {
        for sigma in [0.0, -1.0, f32::NAN] {
            assert_eq!(GaussianKernel::new(sigma).weights, vec![1.0]);
        }
    }

    #[test]
    fn blur_keeps_a_flat_image_flat() {
        let kernel = GaussianKernel::new(1.5);
        let source = vec![0.25; 6 * 4];
        let mut rows = vec![0.0; source.len()];
        let mut both = vec![0.0; source.len()];
        kernel.blur_rows(&source, &mut rows, 6);
        kernel.blur_columns(&rows, &mut both, 6);
        assert!(both.iter().all(|value| (value - 0.25).abs() < 1e-6));
    }
}
