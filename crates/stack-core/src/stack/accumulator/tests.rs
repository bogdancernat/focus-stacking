use super::*;

/// A 3 × 1 frame where every pixel has the same color.
fn solid(red: f32, green: f32, blue: f32) -> LinearImage {
    let pixels = [red, green, blue, 1.0].repeat(3);
    LinearImage::from_pixels(ImageSize::new(3, 1), pixels).unwrap()
}

fn rgb(image: &LinearImage, x: usize) -> [f32; 3] {
    let pixel = &image.pixels()[x * 4..][..3];
    [pixel[0], pixel[1], pixel[2]]
}

fn assert_close(actual: [f32; 3], expected: [f32; 3]) {
    let close = actual
        .iter()
        .zip(expected)
        .all(|(a, e)| (a - e).abs() < 1e-5);
    assert!(close, "got {actual:?}, expected {expected:?}");
}

#[test]
fn sharper_frame_wins() {
    let mut accumulator = Accumulator::new(ImageSize::new(3, 1));
    // Pixel 0: red is sharper. Pixel 1: only blue is sharp. Pixel 2: neither is.
    accumulator
        .add(&solid(1.0, 0.0, 0.0), &[0.9, 0.0, 0.0])
        .unwrap();
    accumulator
        .add(&solid(0.0, 0.0, 1.0), &[0.1, 1.0, 0.0])
        .unwrap();
    let output = accumulator.finish().unwrap();

    assert_close(rgb(&output.image, 0), [0.9, 0.0, 0.1]);
    assert_close(rgb(&output.image, 1), [0.0, 0.0, 1.0]);
    assert_close(rgb(&output.image, 2), [0.5, 0.0, 0.5]);
    assert_eq!(output.depth.sharpest_frames(), &[0, 1, 0]);
    assert_eq!(output.depth.frame_count(), 2);
}

#[test]
fn rejects_mismatched_frames_and_empty_stacks() {
    let mut accumulator = Accumulator::new(ImageSize::new(3, 1));
    let error = accumulator.add(&solid(0.5, 0.5, 0.5), &[1.0]).unwrap_err();
    assert_eq!(
        error,
        AccumulateError::WeightCount {
            expected: 3,
            actual: 1
        }
    );
    assert_eq!(accumulator.finish().unwrap_err(), AccumulateError::NoFrames);
}
