//! Homographies in normalized coordinates: centred, with half the longer edge as 1.

use std::ops::RangeInclusive;

use nalgebra::{Matrix3, Point2, SVector, Vector2};

use crate::align::homography::Homography;
use crate::raster::ImageSize;

/// A plausible homography keeps the homogeneous `w` of each image corner in this
/// range. Outside it, the perspective is far beyond any handheld tilt.
const PLAUSIBLE_CORNER_W: RangeInclusive<f64> = 0.5..=2.0;

/// Plausible area scales between two frames: the scale range of the similarity, squared.
const PLAUSIBLE_AREA_SCALES: RangeInclusive<f64> = 0.25..=4.0;

/// Image corners in normalized coordinates, near enough for checks and convergence.
const NORMALIZED_CORNERS: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)];

/// `[h11, h12, h13, h21, h22, h23, h31, h32]` of a normalized homography with `h33 = 1`.
pub(super) type Params = SVector<f64, 8>;

/// Maps a level's continuous pixel coordinates to normalized ones.
#[derive(Debug, Clone, Copy)]
pub(super) struct Normalization {
    pub(super) centre: Vector2<f64>,
    pub(super) half_extent: f64,
}

impl Normalization {
    /// For level 0 of a pyramid whose largest image is `size`.
    pub(super) fn of(size: ImageSize) -> Self {
        let (width, height) = (f64::from(size.width), f64::from(size.height));
        Self {
            centre: Vector2::new(width / 2.0, height / 2.0),
            half_extent: width.max(height) / 2.0,
        }
    }

    /// For pyramid `level`. Scaled from level 0, not taken from the level's size,
    /// because halving drops odd edges but scales coordinates by exactly 2.
    pub(super) fn at_level(self, level: usize) -> Self {
        let factor = f64::from(1_u32 << level);
        Self {
            centre: self.centre / factor,
            half_extent: self.half_extent / factor,
        }
    }

    /// The matrix taking pixel coordinates to normalized ones.
    fn matrix(self) -> Matrix3<f64> {
        let scale = 1.0 / self.half_extent;
        Matrix3::new(
            scale,
            0.0,
            -self.centre.x * scale,
            0.0,
            scale,
            -self.centre.y * scale,
            0.0,
            0.0,
            1.0,
        )
    }
}

/// Maps the normalized point `(u, v)`, returning it and its homogeneous `w`, or
/// `None` where `w` isn't positive: behind the camera, as it were.
pub(super) fn map_normalized(params: &Params, u: f64, v: f64) -> Option<(Point2<f64>, f64)> {
    let w = params[6] * u + params[7] * v + 1.0;
    if w <= 0.0 {
        return None;
    }
    let x = (params[0] * u + params[1] * v + params[2]) / w;
    let y = (params[3] * u + params[4] * v + params[5]) / w;
    Some((Point2::new(x, y), w))
}

/// How far the image corners move between two parameter sets, at most, in normalized units.
pub(super) fn corner_movement(before: &Params, after: &Params) -> f64 {
    NORMALIZED_CORNERS
        .iter()
        .map(
            |&(u, v)| match (map_normalized(before, u, v), map_normalized(after, u, v)) {
                (Some((a, _)), Some((b, _))) => (a - b).norm(),
                _ => f64::INFINITY,
            },
        )
        .fold(0.0, f64::max)
}

pub(super) fn is_plausible(params: &Params) -> bool {
    let area_scale = params[0] * params[4] - params[1] * params[3];
    PLAUSIBLE_AREA_SCALES.contains(&area_scale)
        && NORMALIZED_CORNERS
            .iter()
            .all(|&(u, v)| PLAUSIBLE_CORNER_W.contains(&(params[6] * u + params[7] * v + 1.0)))
}

/// The normalized parameters of `homography`, or `None` if its `h33` is zero.
pub(super) fn to_params(homography: &Homography, normalization: Normalization) -> Option<Params> {
    let to_normalized = normalization.matrix();
    let matrix = to_normalized * homography.matrix() * to_normalized.try_inverse()?;
    let corner = matrix[(2, 2)];
    if corner.abs() < f64::EPSILON {
        return None;
    }
    let m = matrix / corner;
    Some(Params::from([
        m[(0, 0)],
        m[(0, 1)],
        m[(0, 2)],
        m[(1, 0)],
        m[(1, 1)],
        m[(1, 2)],
        m[(2, 0)],
        m[(2, 1)],
    ]))
}

/// The pixel-coordinate homography of normalized `params`.
pub(super) fn from_params(params: &Params, normalization: Normalization) -> Homography {
    let normalized = Matrix3::new(
        params[0], params[1], params[2], params[3], params[4], params[5], params[6], params[7], 1.0,
    );
    let to_normalized = normalization.matrix();
    // The normalization is a scale and a shift, which always has an inverse.
    let from_normalized = to_normalized
        .try_inverse()
        .expect("a normalization with a positive scale is invertible");
    Homography::from_matrix(from_normalized * normalized * to_normalized)
}
