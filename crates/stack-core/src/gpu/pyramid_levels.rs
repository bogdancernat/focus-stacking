//! The sizes of a Laplacian pyramid's levels.

use crate::raster::ImageSize;

/// The pyramid grows another level only while that level's shorter edge is at least
/// this long, so the top ends 8 to 15 pixels across: coarse enough to hold only the
/// broadest brightness, which is averaged across frames rather than picked.
const MIN_REDUCED_EDGE: u32 = 16;

/// Sizes of the pyramid levels for an image of `size`, from full size up to the top.
///
/// Each level is half the size of the one below, rounded up. There are always at
/// least two levels, so every pyramid has a detail level and a top.
pub(crate) fn pyramid_level_sizes(size: ImageSize) -> Vec<ImageSize> {
    let mut sizes = vec![size];
    let mut level = size;
    loop {
        level = ImageSize::new(level.width.div_ceil(2), level.height.div_ceil(2));
        sizes.push(level);
        if level.width.min(level.height) < MIN_REDUCED_EDGE {
            return sizes;
        }
    }
}

/// The index of the largest level above the full-size one whose longer edge is at
/// most `max_edge`, or the top level if none is that small.
pub(crate) fn first_level_within(sizes: &[ImageSize], max_edge: u32) -> usize {
    let top = sizes.len().saturating_sub(1);
    (1..top)
        .find(|&level| sizes[level].width.max(sizes[level].height) <= max_edge)
        .unwrap_or(top)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sizes(widths_and_heights: &[(u32, u32)]) -> Vec<ImageSize> {
        widths_and_heights
            .iter()
            .map(|&(width, height)| ImageSize::new(width, height))
            .collect()
    }

    #[test]
    fn a_20_megapixel_frame_has_ten_levels_up_to_a_tiny_top() {
        let levels = pyramid_level_sizes(ImageSize::new(5184, 3888));
        assert_eq!(levels.len(), 10);
        assert_eq!(levels[1], ImageSize::new(2592, 1944));
        assert_eq!(levels[9], ImageSize::new(11, 8));
    }

    #[test]
    fn odd_sizes_round_up() {
        let levels = pyramid_level_sizes(ImageSize::new(81, 61));
        assert_eq!(levels, sizes(&[(81, 61), (41, 31), (21, 16), (11, 8)]));
    }

    #[test]
    fn a_tiny_image_still_has_a_detail_level_and_a_top() {
        let levels = pyramid_level_sizes(ImageSize::new(1, 1));
        assert_eq!(levels, sizes(&[(1, 1), (1, 1)]));
    }

    #[test]
    fn the_live_level_is_the_largest_that_fits() {
        let levels = pyramid_level_sizes(ImageSize::new(5184, 3888));
        assert_eq!(first_level_within(&levels, 2048), 2);
        assert_eq!(first_level_within(&levels, 5184), 1);
    }

    #[test]
    fn the_live_level_falls_back_to_the_top() {
        let levels = sizes(&[(100, 100), (50, 50)]);
        assert_eq!(first_level_within(&levels, 10), 1);
    }
}
