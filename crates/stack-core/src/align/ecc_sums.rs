//! The running sums one ECC iteration needs, gathered in a single pass over the
//! pixels, and the parameter update they give.
//!
//! The update follows OpenCV's `findTransformECC`. `N` is the number of warp
//! parameters: 4 for a similarity, 8 for a homography.

use std::ops::Add;

use nalgebra::{SMatrix, SVector};

use super::align_error::AlignError;

/// Sums over the pixels where the warped frame is valid.
///
/// ECC compares zero-mean images, but the means are only known after the pass.
/// So the raw sums are kept, and [`EccSums::zero_mean`] subtracts the means after,
/// using `Σ(x − x̄)(y − ȳ) = Σxy − n·x̄·ȳ`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct EccSums<const N: usize> {
    count: f64,
    /// Σ g, where `g` is a pixel's Jacobian row (frame gradient × warp derivative).
    jacobian: SVector<f64, N>,
    /// Σ g·t, with `t` the reference value.
    jacobian_reference: SVector<f64, N>,
    /// Σ g·i, with `i` the warped frame value.
    jacobian_frame: SVector<f64, N>,
    /// Σ g·gᵀ.
    hessian: SMatrix<f64, N, N>,
    reference: f64,
    frame: f64,
    frame_squared: f64,
    reference_frame: f64,
}

/// The zero-mean quantities of one ECC iteration.
#[derive(Debug, Clone, Copy)]
struct ZeroMeanSums<const N: usize> {
    /// Σ g·gᵀ.
    hessian: SMatrix<f64, N, N>,
    /// Σ g·(t − t̄).
    jacobian_reference: SVector<f64, N>,
    /// Σ g·(i − ī).
    jacobian_frame: SVector<f64, N>,
    /// Σ (i − ī)².
    frame_squared: f64,
    /// Σ (t − t̄)·(i − ī).
    reference_frame: f64,
}

impl<const N: usize> EccSums<N> {
    /// Sums over no pixels.
    pub(crate) fn zero() -> Self {
        Self {
            count: 0.0,
            jacobian: SVector::zeros(),
            jacobian_reference: SVector::zeros(),
            jacobian_frame: SVector::zeros(),
            hessian: SMatrix::zeros(),
            reference: 0.0,
            frame: 0.0,
            frame_squared: 0.0,
            reference_frame: 0.0,
        }
    }

    /// Adds one valid pixel: its Jacobian row, reference value and warped frame value.
    pub(crate) fn add_pixel(&mut self, jacobian: SVector<f64, N>, reference: f64, frame: f64) {
        self.count += 1.0;
        self.jacobian += jacobian;
        self.jacobian_reference += jacobian * reference;
        self.jacobian_frame += jacobian * frame;
        self.hessian += jacobian * jacobian.transpose();
        self.reference += reference;
        self.frame += frame;
        self.frame_squared += frame * frame;
        self.reference_frame += reference * frame;
    }

    /// How many valid pixels were added.
    pub(crate) fn count(&self) -> f64 {
        self.count
    }

    /// The ECC parameter update these sums give, found at pyramid `level`.
    ///
    /// # Errors
    ///
    /// Returns [`AlignError::Featureless`] when the pixels can't pin the parameters
    /// down, and [`AlignError::Uncorrelated`] when a step would lower the correlation.
    pub(crate) fn step(&self, level: usize) -> Result<SVector<f64, N>, AlignError> {
        let sums = self.zero_mean();
        let Some(hessian_inverse) = sums.hessian.try_inverse() else {
            return Err(AlignError::Featureless { level });
        };
        let projected_frame = hessian_inverse * sums.jacobian_frame;
        let numerator = sums.frame_squared - sums.jacobian_frame.dot(&projected_frame);
        let denominator = sums.reference_frame - sums.jacobian_reference.dot(&projected_frame);
        // A step would lower the correlation, so the frames don't match.
        if denominator.is_nan() || denominator <= 0.0 {
            return Err(AlignError::Uncorrelated { level });
        }
        let lambda = numerator / denominator;
        Ok(hessian_inverse * (sums.jacobian_reference * lambda - sums.jacobian_frame))
    }

    /// Subtracts the means, giving the quantities of the ECC update.
    fn zero_mean(&self) -> ZeroMeanSums<N> {
        let count = self.count.max(1.0);
        let mean_reference = self.reference / count;
        let mean_frame = self.frame / count;
        ZeroMeanSums {
            hessian: self.hessian,
            jacobian_reference: self.jacobian_reference - self.jacobian * mean_reference,
            jacobian_frame: self.jacobian_frame - self.jacobian * mean_frame,
            frame_squared: self.frame_squared - count * mean_frame * mean_frame,
            reference_frame: self.reference_frame - count * mean_reference * mean_frame,
        }
    }
}

impl<const N: usize> Add for EccSums<N> {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            count: self.count + other.count,
            jacobian: self.jacobian + other.jacobian,
            jacobian_reference: self.jacobian_reference + other.jacobian_reference,
            jacobian_frame: self.jacobian_frame + other.jacobian_frame,
            hessian: self.hessian + other.hessian,
            reference: self.reference + other.reference,
            frame: self.frame + other.frame,
            frame_squared: self.frame_squared + other.frame_squared,
            reference_frame: self.reference_frame + other.reference_frame,
        }
    }
}
