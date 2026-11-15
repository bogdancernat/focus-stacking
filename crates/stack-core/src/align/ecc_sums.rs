//! The running sums one ECC iteration needs, gathered in a single pass over the pixels.

use std::ops::Add;

use nalgebra::{Matrix4, Vector4};

/// Sums over the pixels where the warped frame is valid.
///
/// ECC compares zero-mean images, but the means are only known after the pass.
/// So the raw sums are kept, and [`EccSums::zero_mean`] subtracts the means after,
/// using `Σ(x − x̄)(y − ȳ) = Σxy − n·x̄·ȳ`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct EccSums {
    count: f64,
    /// Σ g, where `g` is a pixel's Jacobian row (frame gradient × warp derivative).
    jacobian: Vector4<f64>,
    /// Σ g·t, with `t` the reference value.
    jacobian_reference: Vector4<f64>,
    /// Σ g·i, with `i` the warped frame value.
    jacobian_frame: Vector4<f64>,
    /// Σ g·gᵀ.
    hessian: Matrix4<f64>,
    reference: f64,
    frame: f64,
    frame_squared: f64,
    reference_frame: f64,
}

/// The zero-mean quantities of one ECC iteration.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ZeroMeanSums {
    /// Σ g·gᵀ.
    pub(crate) hessian: Matrix4<f64>,
    /// Σ g·(t − t̄).
    pub(crate) jacobian_reference: Vector4<f64>,
    /// Σ g·(i − ī).
    pub(crate) jacobian_frame: Vector4<f64>,
    /// Σ (i − ī)².
    pub(crate) frame_squared: f64,
    /// Σ (t − t̄)·(i − ī).
    pub(crate) reference_frame: f64,
}

impl EccSums {
    /// Sums over no pixels.
    pub(crate) fn zero() -> Self {
        Self {
            count: 0.0,
            jacobian: Vector4::zeros(),
            jacobian_reference: Vector4::zeros(),
            jacobian_frame: Vector4::zeros(),
            hessian: Matrix4::zeros(),
            reference: 0.0,
            frame: 0.0,
            frame_squared: 0.0,
            reference_frame: 0.0,
        }
    }

    /// Adds one valid pixel: its Jacobian row, reference value and warped frame value.
    pub(crate) fn add_pixel(&mut self, jacobian: Vector4<f64>, reference: f64, frame: f64) {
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

    /// Subtracts the means, giving the quantities of the ECC update.
    pub(crate) fn zero_mean(&self) -> ZeroMeanSums {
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

impl Add for EccSums {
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
