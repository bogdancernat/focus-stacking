use nalgebra::{Matrix3, Point2};

use super::*;
use crate::raster::ImageSize;

const SIZE: ImageSize = ImageSize::new(160, 120);

/// Smallest pyramid edge for the tests: 160 × 120, 80 × 60 and 40 × 30.
const MIN_EDGE: u32 = 24;

/// A smooth texture with features at several scales and orientations.
fn texture(point: Point2<f64>) -> f32 {
    let (x, y) = (point.x, point.y);
    let value = (0.21 * x + 0.13 * y).sin()
        + 0.7 * (0.07 * x - 0.19 * y + 1.0).cos()
        + 0.5 * (0.31 * x).sin() * (0.23 * y).cos();
    value as f32
}

/// The texture as seen through `reference_to_frame`: the frame's pixel at `q`
/// shows the texture at `H⁻¹(q)`.
fn pyramid_through(reference_to_frame: &Homography) -> GrayPyramid {
    let frame_to_reference = reference_to_frame.inverse().unwrap();
    let mut values = Vec::with_capacity(SIZE.pixel_count());
    for y in 0..SIZE.height {
        for x in 0..SIZE.width {
            let centre = Point2::new(f64::from(x) + 0.5, f64::from(y) + 0.5);
            values.push(texture(frame_to_reference.apply(centre).unwrap()));
        }
    }
    GrayPyramid::new(GrayImage::new(SIZE, values).unwrap(), MIN_EDGE)
}

/// A tilt: slight scale, rotation, shift and clear perspective.
fn tilt() -> Homography {
    Homography::from_matrix(Matrix3::new(
        1.02, 0.01, 2.0, //
        -0.01, 0.99, -1.5, //
        2e-4, -1.5e-4, 1.0,
    ))
}

#[test]
fn recovers_a_known_tilt() {
    let reference = pyramid_through(&Homography::identity());
    let frame = pyramid_through(&tilt());

    let estimate = estimate_homography(&reference, &frame, &Homography::identity(), 0).unwrap();

    for corner in [
        (0.0, 0.0),
        (160.0, 0.0),
        (0.0, 120.0),
        (160.0, 120.0),
        (80.0, 60.0),
    ] {
        let point = Point2::new(corner.0, corner.1);
        let error = (estimate.apply(point).unwrap() - tilt().apply(point).unwrap()).norm();
        assert!(error < 0.05, "off by {error} px at {point:?}: {estimate:?}");
    }
}

#[test]
fn normalized_params_round_trip() {
    let normalization = Normalization::of(SIZE);
    let params = to_params(&tilt(), normalization).unwrap();
    let back = from_params(&params, normalization);
    let point = Point2::new(150.0, 10.0);
    let error = (back.apply(point).unwrap() - tilt().apply(point).unwrap()).norm();
    assert!(error < 1e-9, "off by {error} px");
}
