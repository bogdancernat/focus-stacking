//! A homography: the most general transform between two photos of a flat scene.

use nalgebra::{Matrix3, Point2};

/// Below this, a homogeneous `w` counts as zero: the point maps to infinity.
const MIN_HOMOGENEOUS_W: f64 = 1e-12;

/// A projective transform of the plane: a 3×3 matrix acting on homogeneous points.
///
/// Covers shift, rotation, scale, shear and perspective, as when a handheld
/// camera tilts between frames.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Homography {
    matrix: Matrix3<f64>,
}

impl Homography {
    /// The transform that leaves every point where it is.
    pub fn identity() -> Self {
        Self {
            matrix: Matrix3::identity(),
        }
    }

    /// Wraps `matrix`, which maps homogeneous points `(x, y, 1)` by multiplication.
    pub fn from_matrix(matrix: Matrix3<f64>) -> Self {
        Self { matrix }
    }

    /// The 3×3 matrix.
    pub fn matrix(&self) -> &Matrix3<f64> {
        &self.matrix
    }

    /// Maps `point`, or returns `None` if it maps to infinity.
    pub fn apply(&self, point: Point2<f64>) -> Option<Point2<f64>> {
        let mapped = self.matrix * point.to_homogeneous();
        if mapped.z.abs() < MIN_HOMOGENEOUS_W {
            return None;
        }
        Some(Point2::new(mapped.x / mapped.z, mapped.y / mapped.z))
    }

    /// The transform that applies `self`, then `next`.
    pub fn then(&self, next: &Self) -> Self {
        Self {
            matrix: next.matrix * self.matrix,
        }
    }

    /// The same transform in coordinates multiplied by `factor`, e.g. from a half-size
    /// image (`factor` 2) to full size: `D·H·D⁻¹` with `D = diag(factor, factor, 1)`.
    pub(crate) fn rescaled(&self, factor: f64) -> Self {
        let mut matrix = self.matrix;
        matrix[(0, 2)] *= factor;
        matrix[(1, 2)] *= factor;
        matrix[(2, 0)] /= factor;
        matrix[(2, 1)] /= factor;
        Self { matrix }
    }

    /// The transform that undoes this one, or `None` if the matrix is singular.
    pub fn inverse(&self) -> Option<Self> {
        let matrix = self.matrix.try_inverse()?;
        Some(Self { matrix })
    }
}

impl Default for Homography {
    fn default() -> Self {
        Self::identity()
    }
}
