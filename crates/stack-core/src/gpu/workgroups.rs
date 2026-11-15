//! How many compute workgroups cover an image, one invocation per pixel.

use crate::raster::ImageSize;

/// Pixels per side of a workgroup. Matches `@workgroup_size(16, 16)` in every image shader:
/// 256 invocations, a good fit for Apple GPUs.
pub(crate) const WORKGROUP_SIDE: u32 = 16;

/// The `(x, y)` workgroup counts that cover every pixel of an image of `size`.
pub(crate) fn workgroups_for(size: ImageSize) -> (u32, u32) {
    (
        size.width.div_ceil(WORKGROUP_SIDE),
        size.height.div_ceil(WORKGROUP_SIDE),
    )
}
