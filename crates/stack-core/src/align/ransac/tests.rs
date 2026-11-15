use nalgebra::{Matrix3, Point2};

use super::*;

/// A handheld-like homography: slight scale, rotation, shift and perspective.
fn truth() -> Homography {
    Homography::from_matrix(Matrix3::new(
        1.02, 0.01, 5.0, //
        -0.008, 0.99, -3.0, //
        1e-5, -2e-5, 1.0,
    ))
}

/// Points on a grid over a 2600 × 1950 image.
fn grid(count_x: u32, count_y: u32) -> Vec<Point2<f64>> {
    (0..count_y)
        .flat_map(|row| {
            (0..count_x).map(move |column| {
                Point2::new(
                    50.0 + f64::from(column) * 2500.0 / f64::from(count_x),
                    40.0 + f64::from(row) * 1870.0 / f64::from(count_y),
                )
            })
        })
        .collect()
}

fn mapped(homography: &Homography, point: Point2<f64>) -> Point2<f64> {
    homography.apply(point).unwrap()
}

fn assert_maps_like_truth(homography: &Homography, tolerance: f64) {
    for corner in [(0.0, 0.0), (2600.0, 0.0), (0.0, 1950.0), (2600.0, 1950.0)] {
        let point = Point2::new(corner.0, corner.1);
        let error = (mapped(homography, point) - mapped(&truth(), point)).norm();
        assert!(error < tolerance, "off by {error} px at {point:?}");
    }
}

#[test]
fn fit_recovers_a_homography_from_exact_matches() {
    let matches: Vec<PointMatch> = grid(3, 2)
        .into_iter()
        .map(|from| PointMatch {
            from,
            to: mapped(&truth(), from),
        })
        .collect();
    let fitted = fit_homography(&matches).unwrap();
    assert_maps_like_truth(&fitted, 1e-6);
}

#[test]
fn ransac_ignores_wrong_matches() {
    let points = grid(10, 10);
    let matches: Vec<PointMatch> = points
        .iter()
        .enumerate()
        .map(|(index, &from)| {
            // Every third match pairs the point with an unrelated one.
            let to = if index % 3 == 0 {
                mapped(&truth(), points[(index * 37 + 11) % points.len()])
            } else {
                // A little alternating noise, as feature positions have.
                let noise = if index % 2 == 0 { 0.3 } else { -0.3 };
                mapped(&truth(), from) + nalgebra::Vector2::new(noise, -noise)
            };
            PointMatch { from, to }
        })
        .collect();

    let fit = ransac_homography(&matches).unwrap();
    assert_eq!(fit.inliers, 66);
    assert_maps_like_truth(&fit.homography, 0.5);
}

#[test]
fn ransac_needs_enough_matches() {
    let matches: Vec<PointMatch> = grid(3, 3)
        .into_iter()
        .map(|from| PointMatch {
            from,
            to: mapped(&truth(), from),
        })
        .collect();
    assert!(ransac_homography(&matches).is_none());
}
