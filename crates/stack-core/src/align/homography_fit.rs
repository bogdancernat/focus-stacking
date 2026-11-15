//! Fitting a homography to point matches by least squares: the normalized DLT.
//!
//! Hartley and Zisserman, "Multiple View Geometry", algorithm 4.2. The points are
//! first moved and scaled to a standard spread, which keeps the solve well conditioned.

use nalgebra::{Matrix3, Point2, SMatrix, SVector, SymmetricEigen};

use super::features::PointMatch;
use super::homography::Homography;

/// A homography has 8 degrees of freedom and each match pins 2, so 4 is the fewest.
pub(crate) const MIN_MATCHES: usize = 4;

/// After normalizing, points lie this far from their centroid on average: √2, as
/// Hartley recommends.
const NORMALIZED_SPREAD: f64 = std::f64::consts::SQRT_2;

/// Below this, `h₃₃` counts as zero and the result can't be scaled to `h₃₃ = 1`.
const MIN_CORNER_ENTRY: f64 = 1e-12;

/// The homography that best maps each match's `from` onto its `to`, in the
/// algebraic least-squares sense. `None` for fewer than [`MIN_MATCHES`] matches or
/// a degenerate set, such as points along one line.
pub(crate) fn fit_homography(matches: &[PointMatch]) -> Option<Homography> {
    if matches.len() < MIN_MATCHES {
        return None;
    }
    let from_normalizer = normalizer(matches.iter().map(|m| m.from))?;
    let to_normalizer = normalizer(matches.iter().map(|m| m.to))?;

    // Accumulate AᵀA rather than A, so the null vector comes from a 9 × 9 matrix
    // however many matches there are.
    let mut normal = SMatrix::<f64, 9, 9>::zeros();
    for point_match in matches {
        let from = apply_affine(&from_normalizer, point_match.from);
        let to = apply_affine(&to_normalizer, point_match.to);
        for row in dlt_rows(from, to) {
            normal += row * row.transpose();
        }
    }
    let eigen = SymmetricEigen::new(normal);
    let h = eigen.eigenvectors.column(eigen.eigenvalues.imin());
    let normalized = Matrix3::new(h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7], h[8]);

    let to_inverse = to_normalizer.try_inverse()?;
    let matrix = to_inverse * normalized * from_normalizer;
    let corner = matrix[(2, 2)];
    if corner.abs() < MIN_CORNER_ENTRY || !matrix.iter().all(|value| value.is_finite()) {
        return None;
    }
    Some(Homography::from_matrix(matrix / corner))
}

/// The two rows of the DLT system `A·h = 0` for one match.
fn dlt_rows(from: Point2<f64>, to: Point2<f64>) -> [SVector<f64, 9>; 2] {
    let (x, y, u, v) = (from.x, from.y, to.x, to.y);
    [
        SVector::from([-x, -y, -1.0, 0.0, 0.0, 0.0, u * x, u * y, u]),
        SVector::from([0.0, 0.0, 0.0, -x, -y, -1.0, v * x, v * y, v]),
    ]
}

/// The similarity that moves `points`' centroid to the origin and scales their mean
/// distance from it to [`NORMALIZED_SPREAD`]. `None` if all points coincide.
fn normalizer(points: impl Iterator<Item = Point2<f64>> + Clone) -> Option<Matrix3<f64>> {
    let count = points.clone().count() as f64;
    let centroid = points
        .clone()
        .fold(Point2::origin(), |sum, point| sum + point.coords / count);
    let spread = points.map(|point| (point - centroid).norm()).sum::<f64>() / count;
    if spread <= 0.0 || !spread.is_finite() {
        return None;
    }
    let scale = NORMALIZED_SPREAD / spread;
    Some(Matrix3::new(
        scale,
        0.0,
        -scale * centroid.x,
        0.0,
        scale,
        -scale * centroid.y,
        0.0,
        0.0,
        1.0,
    ))
}

/// Applies an affine matrix, whose last row is `[0, 0, 1]`.
fn apply_affine(matrix: &Matrix3<f64>, point: Point2<f64>) -> Point2<f64> {
    Point2::from((matrix * point.to_homogeneous()).xy())
}
