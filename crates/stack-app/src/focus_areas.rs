//! Where a frame is in focus, as an overlay for the viewer: what the result took from
//! it, where it should be about as sharp, and where it is blurrier.

use rayon::iter::{IndexedParallelIterator, ParallelIterator};
use rayon::slice::ParallelSliceMut;
use stack_core::{DepthMap, ImageSize, Orientation, PreviewImage};

/// Side of the square of pixels each texel of the overlay stands for. Coarse enough to
/// even out the depth map's noise, and to be made within a frame.
const CELL_SIDE: usize = 8;

/// Frames this many steps from the sharpest one still count as about as sharp.
const NEAR_FRAMES: usize = 2;

/// Red, green, blue and opacity, from 0 to 255.
type Tint = [f32; 4];

/// Over what the result took from the frame. Teal, which wood, metal and skin lack.
const USED: Tint = [0.0, 200.0, 215.0, 120.0];

/// Over areas where the frame should be about as sharp.
const NEAR: Tint = [0.0, 200.0, 215.0, 45.0];

/// Over the rest, where painting from the frame would blur the result.
const BLURRED: Tint = [0.0, 0.0, 0.0, 130.0];

/// The overlay for the frame at `index`, as `depth` numbers them, turned upright by
/// `orientation`.
pub fn overlay(depth: &DepthMap, index: usize, orientation: Orientation) -> Option<PreviewImage> {
    let image = depth.size();
    let (width, height) = (image.width as usize, image.height as usize);
    let columns = width.div_ceil(CELL_SIDE);
    let size = ImageSize::new(
        u32::try_from(columns).ok()?,
        u32::try_from(height.div_ceil(CELL_SIDE)).ok()?,
    );
    let row_bytes = columns * PreviewImage::CHANNELS;
    if row_bytes == 0 {
        return None;
    }
    let mut texels = vec![0; size.pixel_count() * PreviewImage::CHANNELS];
    texels
        .par_chunks_exact_mut(row_bytes)
        .enumerate()
        .for_each(|(cell_row, texels)| {
            let first = cell_row * CELL_SIDE * width;
            let last = (first + CELL_SIDE * width).min(width * height);
            let rows = &depth.sharpest_frames()[first..last];
            let (texels, _) = texels.as_chunks_mut::<{ PreviewImage::CHANNELS }>();
            for (cell, texel) in texels.iter_mut().enumerate() {
                let start = cell * CELL_SIDE;
                let end = (start + CELL_SIDE).min(width);
                let frames = rows
                    .chunks_exact(width)
                    .flat_map(|row| &row[start..end])
                    .map(|&sharpest| usize::from(sharpest));
                *texel = mixed(frames.map(|sharpest| tint(sharpest.abs_diff(index))));
            }
        });
    let overlay = PreviewImage::from_pixels(size, texels).ok()?;
    Some(overlay.upright(orientation))
}

/// The tint where the sharpest frame is `distance` frames away.
fn tint(distance: usize) -> Tint {
    match distance {
        0 => USED,
        1..=NEAR_FRAMES => NEAR,
        _ => BLURRED,
    }
}

/// The average of `tints`, each color weighted by its opacity.
fn mixed(tints: impl Iterator<Item = Tint>) -> [u8; 4] {
    let mut sum = [0.0_f32; 4];
    let mut count = 0.0_f32;
    for [red, green, blue, opacity] in tints {
        sum[0] += red * opacity;
        sum[1] += green * opacity;
        sum[2] += blue * opacity;
        sum[3] += opacity;
        count += 1.0;
    }
    let [red, green, blue, opacity] = sum;
    let color = |channel: f32| (channel / opacity.max(1.0)).round() as u8;
    let opacity = (opacity / count.max(1.0)).round() as u8;
    [color(red), color(green), color(blue), opacity]
}
