use nalgebra::Point2;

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

/// The texture as seen through `reference_to_frame`: the frame shows at `S(p)` what
/// the reference shows at `p`, so its pixel at `q` shows the texture at `S⁻¹(q)`.
fn pyramid_through(reference_to_frame: &Similarity) -> GrayPyramid {
    let frame_to_reference = reference_to_frame.inverse().unwrap();
    let mut values = Vec::with_capacity(SIZE.pixel_count());
    for y in 0..SIZE.height {
        for x in 0..SIZE.width {
            let centre = Point2::new(f64::from(x) + 0.5, f64::from(y) + 0.5);
            values.push(texture(frame_to_reference.apply(centre)));
        }
    }
    GrayPyramid::new(GrayImage::new(SIZE, values).unwrap(), MIN_EDGE)
}

#[test]
fn recovers_a_known_shift_scale_and_rotation() {
    let truth = Similarity::new(1.03, 0.01, Vector2::new(3.2, -2.4));
    let reference = pyramid_through(&Similarity::IDENTITY);
    let frame = pyramid_through(&truth);
    assert_eq!(reference.levels().len(), 3);

    let estimate = estimate_similarity(&reference, &frame, &Similarity::IDENTITY).unwrap();

    // Compare where both map the corners and the centre, in pixels.
    for corner in [
        (0.0, 0.0),
        (160.0, 0.0),
        (0.0, 120.0),
        (160.0, 120.0),
        (80.0, 60.0),
    ] {
        let point = Point2::new(corner.0, corner.1);
        let error = (estimate.apply(point) - truth.apply(point)).norm();
        assert!(error < 0.05, "off by {error} px at {point:?}: {estimate:?}");
    }
}

#[test]
fn identical_frames_give_the_identity() {
    let reference = pyramid_through(&Similarity::IDENTITY);
    let frame = pyramid_through(&Similarity::IDENTITY);
    let guess = Similarity::new(1.01, 0.0, Vector2::new(1.0, 0.5));
    let estimate = estimate_similarity(&reference, &frame, &guess).unwrap();
    let error = (estimate.apply(Point2::new(160.0, 120.0)) - Point2::new(160.0, 120.0)).norm();
    assert!(error < 0.01, "off by {error} px: {estimate:?}");
}

#[test]
fn rejects_frames_of_different_sizes() {
    let reference = pyramid_through(&Similarity::IDENTITY);
    let small = GrayImage::new(ImageSize::new(4, 4), vec![0.0; 16]).unwrap();
    let frame = GrayPyramid::new(small, MIN_EDGE);
    let error = estimate_similarity(&reference, &frame, &Similarity::IDENTITY).unwrap_err();
    assert!(matches!(error, AlignError::SizeMismatch { .. }));
}
