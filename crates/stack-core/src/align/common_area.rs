//! The part of the reference's pixel grid that every aligned frame covers.

use nalgebra::Point2;

use super::homography::Homography;
use crate::raster::{ImageSize, PixelRect};

/// Pixels this close outside a frame still count as covered. The warp repeats the
/// frame's edge pixels there, which is invisible this close, and the tolerance keeps
/// float rounding from cropping the reference's own edge pixels.
const EDGE_TOLERANCE_PIXELS: f64 = 0.01;

/// An axis-aligned area of the reference, narrowed by each frame to the part it covers.
///
/// Bounds are continuous coordinates of pixel centres, which lie at `(x + 0.5, y + 0.5)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CommonArea {
    size: ImageSize,
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl CommonArea {
    /// The whole of an image of `size`, before any frame narrows it.
    pub(crate) fn new(size: ImageSize) -> Self {
        let (last_x, last_y) = last_centres(size);
        Self {
            size,
            left: 0.5,
            top: 0.5,
            right: last_x,
            bottom: last_y,
        }
    }

    /// Narrows the area to the reference points that `reference_to_frame` maps inside
    /// the frame, which has the reference's size.
    ///
    /// Keeps a rectangle inside the frame's outline as the reference sees it: exact
    /// for shifts and scales, slightly cautious for small rotations and tilts.
    pub(crate) fn include(&mut self, reference_to_frame: &Homography) {
        let (last_x, last_y) = last_centres(self.size);
        let corners = reference_to_frame.inverse().and_then(|frame_to_reference| {
            let corner = |x, y| frame_to_reference.apply(Point2::new(x, y));
            Some([
                corner(0.5, 0.5)?,
                corner(last_x, 0.5)?,
                corner(0.5, last_y)?,
                corner(last_x, last_y)?,
            ])
        });
        let Some([top_left, top_right, bottom_left, bottom_right]) = corners else {
            // The frame maps to a point or to infinity, so it covers no pixel.
            self.right = f64::NEG_INFINITY;
            return;
        };

        self.left = self.left.max(top_left.x).max(bottom_left.x);
        self.right = self.right.min(top_right.x).min(bottom_right.x);
        self.top = self.top.max(top_left.y).max(top_right.y);
        self.bottom = self.bottom.min(bottom_left.y).min(bottom_right.y);
    }

    /// The whole pixels inside the area, or `None` if it holds none.
    pub(crate) fn pixels(&self) -> Option<PixelRect> {
        let (x, width) = pixel_span(self.left, self.right, self.size.width)?;
        let (y, height) = pixel_span(self.top, self.bottom, self.size.height)?;
        Some(PixelRect::new(x, y, ImageSize::new(width, height)))
    }
}

/// The centre of the last column and of the last row.
fn last_centres(size: ImageSize) -> (f64, f64) {
    (f64::from(size.width) - 0.5, f64::from(size.height) - 0.5)
}

/// The first pixel, and the number of pixels, whose centres lie between `low` and
/// `high`, among the `len` pixels of a row or column.
fn pixel_span(low: f64, high: f64, len: u32) -> Option<(u32, u32)> {
    // Pixel `i` has its centre at `i + 0.5`.
    let first = (low - 0.5 - EDGE_TOLERANCE_PIXELS).ceil().max(0.0);
    let last = (high - 0.5 + EDGE_TOLERANCE_PIXELS)
        .floor()
        .min(f64::from(len) - 1.0);
    if last < first {
        return None;
    }
    // Both are whole numbers in `0..len` here, so the casts are exact.
    Some((first as u32, (last - first) as u32 + 1))
}

#[cfg(test)]
mod tests {
    use nalgebra::Vector2;

    use super::*;
    use crate::align::similarity::Similarity;

    const SIZE: ImageSize = ImageSize::new(100, 80);

    fn area_of(transforms: &[Similarity]) -> Option<PixelRect> {
        let mut area = CommonArea::new(SIZE);
        for transform in transforms {
            area.include(&transform.to_homography());
        }
        area.pixels()
    }

    /// Scales by `scale` about the image centre.
    fn zoom(scale: f64) -> Similarity {
        let centre = Vector2::new(50.0, 40.0);
        Similarity::new(scale, 0.0, centre - centre * scale)
    }

    #[test]
    fn the_reference_covers_every_pixel() {
        let whole = PixelRect::new(0, 0, SIZE);
        assert_eq!(area_of(&[Similarity::IDENTITY]), Some(whole));
    }

    #[test]
    fn a_shift_crops_the_edges_it_uncovers() {
        // Reference pixel x lands on frame pixel x + 3.2, so the last 4 columns fall off.
        // Reference pixel y lands on frame pixel y - 2.4, so the first 3 rows fall off.
        let shift = Similarity::new(1.0, 0.0, Vector2::new(3.2, -2.4));
        let expected = PixelRect::new(0, 3, ImageSize::new(96, 77));
        assert_eq!(area_of(&[shift]), Some(expected));
    }

    #[test]
    fn zooming_in_crops_every_side_and_zooming_out_none() {
        // The frame covers reference points within 49.5 / 1.1 = 45 px of the centre
        // across (columns 5 to 94), and 39.5 / 1.1 = 35.9 px down (rows 4 to 75).
        let expected = PixelRect::new(5, 4, ImageSize::new(90, 72));
        assert_eq!(area_of(&[zoom(1.1)]), Some(expected));
        assert_eq!(area_of(&[zoom(0.9)]), Some(PixelRect::new(0, 0, SIZE)));
    }

    #[test]
    fn frames_shifted_apart_share_only_the_middle() {
        let left = Similarity::new(1.0, 0.0, Vector2::new(-10.0, 0.0));
        let right = Similarity::new(1.0, 0.0, Vector2::new(10.0, 0.0));
        let expected = PixelRect::new(10, 0, ImageSize::new(80, 80));
        assert_eq!(area_of(&[left, right]), Some(expected));
        let far = Similarity::new(1.0, 0.0, Vector2::new(200.0, 0.0));
        assert_eq!(area_of(&[far]), None);
    }
}
