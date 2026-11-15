//! Successively halved luminance images, for coarse-to-fine alignment.

use super::gray_image::GrayImage;

/// Luminance images from full size down, each half the width and height of the one before.
///
/// Alignment starts on the smallest level, where large shifts are only a few pixels,
/// then refines on larger levels. A point `p` on level `k` is the point `p / 2` on
/// level `k + 1`.
#[derive(Debug)]
pub(crate) struct GrayPyramid {
    /// Level 0 is the full-size image.
    levels: Vec<GrayImage>,
}

impl GrayPyramid {
    /// Builds the pyramid of `base`, halving while the shorter edge stays at least `min_edge`.
    ///
    /// Level 0 is always `base`, even when it is already smaller than `min_edge`.
    pub(crate) fn new(base: GrayImage, min_edge: u32) -> Self {
        let mut levels = Vec::new();
        let mut smallest = base;
        loop {
            let size = smallest.size();
            if size.width.min(size.height) / 2 < min_edge {
                levels.push(smallest);
                return Self { levels };
            }
            let half = smallest.half_size();
            levels.push(smallest);
            smallest = half;
        }
    }

    /// The levels, from full size (level 0) down to the smallest.
    pub(crate) fn levels(&self) -> &[GrayImage] {
        &self.levels
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::ImageSize;

    fn flat(width: u32, height: u32, value: f32) -> GrayImage {
        let size = ImageSize::new(width, height);
        GrayImage::new(size, vec![value; size.pixel_count()]).unwrap()
    }

    #[test]
    fn halves_until_the_shorter_edge_would_drop_below_the_minimum() {
        let pyramid = GrayPyramid::new(flat(100, 60, 0.5), 16);
        let sizes: Vec<ImageSize> = pyramid.levels().iter().map(GrayImage::size).collect();
        assert_eq!(sizes, [ImageSize::new(100, 60), ImageSize::new(50, 30)]);
        assert!(
            pyramid.levels()[1]
                .values()
                .iter()
                .all(|&value| value == 0.5)
        );
    }

    #[test]
    fn keeps_a_small_base_as_the_only_level() {
        let pyramid = GrayPyramid::new(flat(8, 8, 1.0), 16);
        assert_eq!(pyramid.levels().len(), 1);
    }
}
