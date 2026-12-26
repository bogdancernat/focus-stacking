//! Tests of painting on small images of one brightness, a few tiles large.

use super::*;

const SIZE: ImageSize = ImageSize::new(300, 200);

const BRUSH: Brush = Brush {
    radius: 5.0,
    softness: 0.4,
};

fn image(value: f32) -> LinearImage {
    let pixels = [value, value, value, 1.0].repeat(SIZE.pixel_count());
    LinearImage::from_pixels(SIZE, pixels).expect("one value per channel")
}

fn stroke(canvas: &mut RetouchCanvas, source: StrokeSource<'_>, points: &[(f32, f32)]) {
    for &(x, y) in points {
        canvas.paint(BRUSH, StrokePoint { x, y }, source);
    }
    canvas.finish_stroke();
}

/// The red value of pixel (x, y) as painted.
fn at(canvas: &RetouchCanvas, x: usize, y: usize) -> f32 {
    painted(canvas)[(y * SIZE.row_len() + x) * LinearImage::CHANNELS]
}

/// The whole image as painted.
fn painted(canvas: &RetouchCanvas) -> Vec<f32> {
    let mut pixels = canvas.result.pixels().to_vec();
    for (tile, tile_pixels) in &canvas.retouched.tiles {
        let area = tile.area(SIZE).expect("tiles lie in the image");
        let row_len = area.size.row_len() * LinearImage::CHANNELS;
        for (row, values) in (0..).zip(tile_pixels.chunks(row_len)) {
            pixels[super::super::retouched_tiles::row_in(SIZE, area, row)].copy_from_slice(values);
        }
    }
    pixels
}

#[test]
fn a_stroke_copies_the_frame_along_its_path_only() {
    let mut canvas = RetouchCanvas::new(image(0.0));
    // Across the border between two tiles, at x = 128.
    let path = [(110.5, 10.5), (150.5, 10.5)];
    stroke(&mut canvas, StrokeSource::Frame(&image(1.0)), &path);
    for (x, y) in [(110, 10), (127, 10), (128, 10), (130, 12), (150, 8)] {
        assert_eq!(at(&canvas, x, y), 1.0, "({x}, {y})");
    }
    assert_eq!(at(&canvas, 130, 14), 0.5);
    for (x, y) in [(130, 15), (104, 10), (156, 10), (130, 190)] {
        assert_eq!(at(&canvas, x, y), 0.0, "({x}, {y})");
    }
    assert_eq!(canvas.retouched.tiles.len(), 2);
}

#[test]
fn erasing_brings_the_result_back() {
    let mut canvas = RetouchCanvas::new(image(0.25));
    let path = [(10.5, 10.5), (30.5, 10.5)];
    stroke(&mut canvas, StrokeSource::Frame(&image(1.0)), &path);
    stroke(&mut canvas, StrokeSource::Result, &path[..1]);
    assert_eq!(at(&canvas, 10, 10), 0.25);
    assert_eq!(at(&canvas, 25, 10), 1.0);
}

#[test]
fn a_stroke_crossing_itself_covers_no_more() {
    let frame = image(1.0);
    let (from, to) = ((110.5, 10.5), (150.5, 10.5));
    let mut once = RetouchCanvas::new(image(0.0));
    stroke(&mut once, StrokeSource::Frame(&frame), &[from, to]);
    let mut twice = RetouchCanvas::new(image(0.0));
    stroke(&mut twice, StrokeSource::Frame(&frame), &[from, to, from]);
    assert!(painted(&once) == painted(&twice), "the strokes differ");
}

#[test]
fn strokes_past_the_edges_touch_only_what_is_inside() {
    let frame = image(1.0);
    let mut canvas = RetouchCanvas::new(image(0.0));
    let corners = [[(-3.0, -3.0), (0.5, 0.5)], [(299.5, 199.5), (320.0, 220.0)]];
    for path in corners {
        stroke(&mut canvas, StrokeSource::Frame(&frame), &path);
    }
    assert_eq!(at(&canvas, 0, 0), 1.0);
    assert_eq!(at(&canvas, 299, 199), 1.0);
    let tiles = canvas.retouched.tiles.len();
    for outside in [(-50.0, 10.0), (390.0, 10.0), (10.0, -50.0), (10.0, 290.0)] {
        stroke(&mut canvas, StrokeSource::Frame(&frame), &[outside]);
    }
    assert_eq!(canvas.retouched.tiles.len(), tiles);
}

#[test]
fn changes_hold_what_was_painted_and_are_taken_once() {
    let mut canvas = RetouchCanvas::new(image(0.0));
    stroke(
        &mut canvas,
        StrokeSource::Frame(&image(1.0)),
        &[(290.0, 190.0)],
    );
    let changes = canvas.take_changes();
    let [change] = changes.as_slice() else {
        panic!("one tile changed, not {}", changes.len());
    };
    assert_eq!((change.x, change.y), (256, 128));
    // Smaller than a whole tile, at the image's corner.
    assert_eq!(change.image.size(), ImageSize::new(44, 72));
    assert!(canvas.take_changes().is_empty());
}

#[test]
fn undo_and_redo_step_through_the_strokes() {
    let mut canvas = RetouchCanvas::new(image(0.0));
    let states: Vec<Vec<f32>> = [(0.5, 20.0), (1.0, 23.0), (0.25, 130.0)]
        .into_iter()
        .map(|(value, x)| {
            let before = painted(&canvas);
            stroke(
                &mut canvas,
                StrokeSource::Frame(&image(value)),
                &[(x, 20.0)],
            );
            before
        })
        .collect();
    let last = painted(&canvas);
    for state in states.iter().rev() {
        canvas.undo();
        assert!(painted(&canvas) == *state, "undo gave another image");
    }
    assert!(!canvas.can_undo());
    assert!(canvas.retouched.tiles.is_empty());
    for state in states[1..].iter().chain([&last]) {
        canvas.redo();
        assert!(painted(&canvas) == *state, "redo gave another image");
    }
    assert!(!canvas.can_redo());
}

#[test]
fn a_new_stroke_drops_what_was_undone() {
    let mut canvas = RetouchCanvas::new(image(0.0));
    let frame = image(1.0);
    stroke(&mut canvas, StrokeSource::Frame(&frame), &[(20.0, 20.0)]);
    canvas.undo();
    stroke(&mut canvas, StrokeSource::Frame(&frame), &[(90.0, 20.0)]);
    assert!(!canvas.can_redo());
    assert_eq!(at(&canvas, 20, 20), 0.0);
    assert_eq!(at(&canvas, 90, 20), 1.0);
}
