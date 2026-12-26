//! Tests of blending strokes, on small images of one brightness.

use super::*;
use crate::raster::ImageSize;

const SIZE: ImageSize = ImageSize::new(40, 30);

fn image(value: f32) -> LinearImage {
    let pixels = [value, value, value, 1.0].repeat(SIZE.pixel_count());
    LinearImage::from_pixels(SIZE, pixels).expect("one value per channel")
}

fn stroke(source: StrokeSource, points: &[(f32, f32)]) -> Stroke {
    Stroke {
        source,
        brush: Brush {
            radius: 5.0,
            softness: 0.4,
        },
        points: points.iter().map(|&(x, y)| StrokePoint { x, y }).collect(),
    }
}

/// The red value of pixel (x, y).
fn at(image: &LinearImage, x: usize, y: usize) -> f32 {
    image.pixels()[(y * SIZE.row_len() + x) * LinearImage::CHANNELS]
}

#[test]
fn a_stroke_copies_the_source_along_its_path_only() {
    let mut canvas = image(0.0);
    let path = [(10.5, 10.5), (30.5, 10.5)];
    stroke(StrokeSource::Frame(3), &path).blend(&image(1.0), &mut canvas);
    // On the path, between its points, and inside the core.
    for (x, y) in [(10, 10), (20, 10), (20, 12), (30, 8)] {
        assert_eq!(at(&canvas, x, y), 1.0, "({x}, {y})");
    }
    assert_eq!(at(&canvas, 20, 14), 0.5);
    for (x, y) in [(20, 15), (4, 10), (36, 10), (20, 29)] {
        assert_eq!(at(&canvas, x, y), 0.0, "({x}, {y})");
    }
}

#[test]
fn erasing_brings_the_result_back() {
    let result = image(0.25);
    let mut canvas = image(0.25);
    stroke(StrokeSource::Frame(0), &[(10.5, 10.5), (30.5, 10.5)]).blend(&image(1.0), &mut canvas);
    stroke(StrokeSource::Result, &[(10.5, 10.5)]).blend(&result, &mut canvas);
    assert_eq!(at(&canvas, 10, 10), 0.25);
    assert_eq!(at(&canvas, 25, 10), 1.0);
}

#[test]
fn a_stroke_crossing_itself_covers_no_more() {
    let mut once = image(0.0);
    let mut twice = image(0.0);
    let (from, to) = ((10.5, 10.5), (30.5, 10.5));
    stroke(StrokeSource::Frame(0), &[from, to]).blend(&image(1.0), &mut once);
    stroke(StrokeSource::Frame(0), &[from, to, from]).blend(&image(1.0), &mut twice);
    assert_eq!(once.pixels(), twice.pixels());
}

#[test]
fn strokes_past_the_edges_touch_only_what_is_inside() {
    let mut canvas = image(0.0);
    let source = image(1.0);
    stroke(StrokeSource::Frame(0), &[(-3.0, -3.0), (0.5, 0.5)]).blend(&source, &mut canvas);
    stroke(StrokeSource::Frame(0), &[(39.5, 29.5), (60.0, 50.0)]).blend(&source, &mut canvas);
    assert_eq!(at(&canvas, 0, 0), 1.0);
    assert_eq!(at(&canvas, 39, 29), 1.0);
    assert_eq!(at(&canvas, 20, 15), 0.0);

    let before = canvas.pixels().to_vec();
    for outside in [(-50.0, 10.0), (90.0, 10.0), (10.0, -50.0), (10.0, 90.0)] {
        stroke(StrokeSource::Frame(0), &[outside]).blend(&source, &mut canvas);
    }
    stroke(StrokeSource::Frame(0), &[]).blend(&source, &mut canvas);
    assert_eq!(canvas.pixels(), before);
}
