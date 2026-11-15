//! A similarity transform: uniform scale, rotation and shift.

use nalgebra::{Matrix3, Point2, Vector2};

use super::homography::Homography;

/// Maps points by a uniform scale, a rotation and a shift: what focus breathing
/// and a slightly bumped tripod do to a frame.
///
/// Stored as `p' = [a −b; b a]·p + t`, where `a = scale·cos(angle)` and
/// `b = scale·sin(angle)`. This form is linear in its four parameters, which
/// suits gradient-based estimation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Similarity {
    a: f64,
    b: f64,
    shift: Vector2<f64>,
}

impl Similarity {
    /// The transform that leaves every point where it is.
    pub const IDENTITY: Self = Self {
        a: 1.0,
        b: 0.0,
        shift: Vector2::new(0.0, 0.0),
    };

    /// Scales by `scale` and rotates by `angle` radians (counter-clockwise for a
    /// y-up axis, clockwise on screen) about the origin, then shifts by `shift`.
    pub fn new(scale: f64, angle: f64, shift: Vector2<f64>) -> Self {
        Self {
            a: scale * angle.cos(),
            b: scale * angle.sin(),
            shift,
        }
    }

    /// The uniform scale factor.
    pub fn scale(&self) -> f64 {
        self.a.hypot(self.b)
    }

    /// The rotation, in radians.
    pub fn angle(&self) -> f64 {
        self.b.atan2(self.a)
    }

    /// The shift applied after scaling and rotating.
    pub fn shift(&self) -> Vector2<f64> {
        self.shift
    }

    /// Maps `point`.
    pub fn apply(&self, point: Point2<f64>) -> Point2<f64> {
        Point2::new(
            self.a * point.x - self.b * point.y + self.shift.x,
            self.b * point.x + self.a * point.y + self.shift.y,
        )
    }

    /// The transform that applies `self`, then `next`.
    pub fn then(&self, next: &Self) -> Self {
        Self {
            a: next.a * self.a - next.b * self.b,
            b: next.a * self.b + next.b * self.a,
            shift: next.rotate_and_scale(self.shift) + next.shift,
        }
    }

    /// The transform that undoes this one, or `None` if its scale is zero.
    pub fn inverse(&self) -> Option<Self> {
        let scale_squared = self.a * self.a + self.b * self.b;
        if scale_squared == 0.0 {
            return None;
        }
        let linear = Self {
            a: self.a / scale_squared,
            b: -self.b / scale_squared,
            shift: Vector2::zeros(),
        };
        Some(Self {
            shift: -linear.rotate_and_scale(self.shift),
            ..linear
        })
    }

    /// The same transform as a homography.
    pub fn to_homography(&self) -> Homography {
        Homography::from_matrix(Matrix3::new(
            self.a,
            -self.b,
            self.shift.x,
            self.b,
            self.a,
            self.shift.y,
            0.0,
            0.0,
            1.0,
        ))
    }

    /// The same transform in coordinates multiplied by `factor`, e.g. from a half-size
    /// image (`factor` 2) to full size: the shift scales, while scale and rotation stay.
    pub(crate) fn rescaled(&self, factor: f64) -> Self {
        Self {
            shift: self.shift * factor,
            ..*self
        }
    }

    /// The four parameters `[a, b, shift x, shift y]` of `[a −b; b a]·p + shift`.
    pub(crate) fn params(&self) -> [f64; 4] {
        [self.a, self.b, self.shift.x, self.shift.y]
    }

    /// Builds a transform from parameters in the order of [`Similarity::params`].
    pub(crate) fn from_params([a, b, shift_x, shift_y]: [f64; 4]) -> Self {
        Self {
            a,
            b,
            shift: Vector2::new(shift_x, shift_y),
        }
    }

    fn rotate_and_scale(&self, vector: Vector2<f64>) -> Vector2<f64> {
        Vector2::new(
            self.a * vector.x - self.b * vector.y,
            self.b * vector.x + self.a * vector.y,
        )
    }
}

impl Default for Similarity {
    fn default() -> Self {
        Self::IDENTITY
    }
}

#[cfg(test)]
mod tests;
