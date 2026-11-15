//! Writing a depth map as an 8-bit grayscale PNG, for checking the focus measure by eye.

use std::path::Path;

use image::{ExtendedColorType, ImageError, ImageFormat};
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use crate::stack::DepthMap;

/// Brightness of the first (nearest) frame. Later frames get darker, down to 0.
const NEAREST_BRIGHTNESS: u32 = 255;

/// Error returned when a depth map cannot be saved.
#[derive(Debug, thiserror::Error)]
#[error("cannot save the depth map")]
pub struct DepthExportError(#[from] ImageError);

/// Saves `depth` at `path` as an 8-bit grayscale PNG, replacing any existing file.
///
/// The first frame, focused nearest, is white and the last is black, evenly spaced between.
///
/// # Errors
///
/// Returns [`DepthExportError`] when the file cannot be created or written.
pub fn write_depth_png(depth: &DepthMap, path: &Path) -> Result<(), DepthExportError> {
    // At least 1, so a single-frame stack doesn't divide by zero.
    let last_index = u32::try_from(depth.frame_count().saturating_sub(1))
        .unwrap_or(u32::MAX)
        .max(1);
    let pixels: Vec<u8> = depth
        .sharpest_frames()
        .par_iter()
        .map(|&index| brightness(index, last_index))
        .collect();

    let size = depth.size();
    image::save_buffer_with_format(
        path,
        &pixels,
        size.width,
        size.height,
        ExtendedColorType::L8,
        ImageFormat::Png,
    )?;
    tracing::info!("{}: wrote {size} depth map", path.display());
    Ok(())
}

/// Maps frame `index` of `0..=last_index` to a gray level, nearest brightest.
fn brightness(index: u16, last_index: u32) -> u8 {
    let darkening = u32::from(index).min(last_index) * NEAREST_BRIGHTNESS / last_index;
    // In 0..=255, since `darkening` is at most `NEAREST_BRIGHTNESS`.
    u8::try_from(NEAREST_BRIGHTNESS - darkening).unwrap_or(0)
}
