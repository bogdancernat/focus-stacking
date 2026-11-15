use super::*;

const TOLERANCE: f64 = 1e-9;

fn assert_close(actual: Point2<f64>, expected: Point2<f64>) {
    let distance = (actual - expected).norm();
    assert!(
        distance < TOLERANCE,
        "got {actual:?}, expected {expected:?}"
    );
}

fn sample_points() -> [Point2<f64>; 4] {
    [
        Point2::new(0.0, 0.0),
        Point2::new(100.0, -40.0),
        Point2::new(-2592.0, 1944.0),
        Point2::new(0.5, 3.25),
    ]
}

fn breathing() -> Similarity {
    Similarity::new(1.02, 0.003, Vector2::new(3.5, -2.25))
}

fn bump() -> Similarity {
    Similarity::new(0.97, -0.05, Vector2::new(-10.0, 7.0))
}

#[test]
fn reports_the_scale_angle_and_shift_it_was_built_from() {
    let transform = breathing();
    assert!((transform.scale() - 1.02).abs() < TOLERANCE);
    assert!((transform.angle() - 0.003).abs() < TOLERANCE);
    assert_eq!(transform.shift(), Vector2::new(3.5, -2.25));
    assert_close(
        Similarity::IDENTITY.apply(Point2::new(4.0, 5.0)),
        Point2::new(4.0, 5.0),
    );
}

#[test]
fn then_applies_self_first() {
    let combined = breathing().then(&bump());
    for point in sample_points() {
        assert_close(
            combined.apply(point),
            bump().apply(breathing().apply(point)),
        );
    }
}

#[test]
fn inverse_undoes_the_transform() {
    let inverse = breathing().inverse().unwrap();
    for point in sample_points() {
        assert_close(inverse.apply(breathing().apply(point)), point);
    }
    assert_eq!(Similarity::new(0.0, 1.0, Vector2::zeros()).inverse(), None);
}

#[test]
fn homography_maps_points_the_same_way() {
    let transform = breathing().then(&bump());
    let homography = transform.to_homography();
    for point in sample_points() {
        assert_close(homography.apply(point).unwrap(), transform.apply(point));
    }

    let undone = homography.then(&homography.inverse().unwrap());
    for point in sample_points() {
        assert_close(undone.apply(point).unwrap(), point);
    }
}

#[test]
fn homography_sends_points_on_the_horizon_to_infinity() {
    let perspective = Homography::from_matrix(Matrix3::new(
        1.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, //
        0.01, 0.0, 1.0,
    ));
    assert_eq!(perspective.apply(Point2::new(-100.0, 5.0)), None);
    assert!(perspective.apply(Point2::new(100.0, 5.0)).is_some());
}

#[test]
fn rescaled_maps_scaled_points_to_scaled_points() {
    let half_size = breathing();
    let full_size = half_size.rescaled(2.0);
    for point in sample_points() {
        let expected = Point2::from(half_size.apply(point).coords * 2.0);
        assert_close(full_size.apply(Point2::from(point.coords * 2.0)), expected);
    }
}
