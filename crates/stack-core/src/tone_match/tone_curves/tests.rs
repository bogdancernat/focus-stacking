use super::*;
use crate::raster::{ImageSize, PreviewImage, srgb};

/// Opaque gray pixels at every 8-bit level, darkest first.
fn gray_ramp() -> PreviewImage {
    let pixels = (0..=u8::MAX)
        .flat_map(|level| [level, level, level, u8::MAX])
        .collect();
    PreviewImage::from_pixels(ImageSize::new(256, 1), pixels).unwrap()
}

/// A one-row linear image of opaque gray pixels at `values`.
fn linear_row(values: &[f32]) -> LinearImage {
    let pixels = values
        .iter()
        .flat_map(|&value| [value, value, value, 1.0])
        .collect();
    let width = u32::try_from(values.len()).unwrap();
    LinearImage::from_pixels(ImageSize::new(width, 1), pixels).unwrap()
}

fn ramp_in_linear_light() -> Vec<f32> {
    (0..=u8::MAX).map(srgb::decode_byte).collect()
}

fn assert_close(actual: [f32; 3], expected: f32) {
    for value in actual {
        assert!((value - expected).abs() < 1e-6, "{value} vs {expected}");
    }
}

#[test]
fn matching_an_image_to_itself_changes_nothing() {
    let target = ToneTarget::of(&gray_ramp()).unwrap();
    let levels = ramp_in_linear_light();
    let curves = ToneCurves::fit(&linear_row(&levels), &target).unwrap();
    for &level in &levels {
        assert_close(curves.apply([level; 3]), level);
    }
}

#[test]
fn a_darker_copy_is_brightened_back() {
    let target = ToneTarget::of(&gray_ramp()).unwrap();
    let levels = ramp_in_linear_light();
    let darker: Vec<f32> = levels.iter().map(|level| level * 0.5).collect();
    let curves = ToneCurves::fit(&linear_row(&darker), &target).unwrap();
    for (&dark, &level) in darker.iter().zip(&levels) {
        assert_close(curves.apply([dark; 3]), level);
    }
}

#[test]
fn curves_never_go_down_even_with_clipped_highlights() {
    let target = ToneTarget::of(&gray_ramp()).unwrap();
    // The brightest third clipped to one value, as blown highlights are.
    let clipped: Vec<f32> = ramp_in_linear_light()
        .iter()
        .map(|level| level.min(0.4))
        .collect();
    let curves = ToneCurves::fit(&linear_row(&clipped), &target).unwrap();
    let mut previous = f32::NEG_INFINITY;
    for step in -100..=1500 {
        let [red, _, _] = curves.apply([step as f32 / 1000.0; 3]);
        assert!(red >= previous, "{red} after {previous} at step {step}");
        previous = red;
    }
}

#[test]
fn empty_images_have_no_curves() {
    let empty = PreviewImage::from_pixels(ImageSize::new(0, 0), Vec::new()).unwrap();
    assert_eq!(ToneTarget::of(&empty), None);
    let target = ToneTarget::of(&gray_ramp()).unwrap();
    assert_eq!(ToneCurves::fit(&linear_row(&[]), &target), None);
}
