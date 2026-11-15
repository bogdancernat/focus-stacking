//! Writing a depth map as an 8-bit grayscale PNG, for checking the focus measure by eye.

use std::path::Path;

use image::{ExtendedColorType, ImageError, ImageFormat};

use crate::stack::DepthMap;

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
    let pixels = depth.gray_levels();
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
