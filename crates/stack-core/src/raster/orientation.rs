//! Which way up a frame's pixels are meant to be shown, from how the camera was held.

use super::ImageSize;

/// How to turn or mirror an image's stored pixels to show it upright, as the Exif
/// `Orientation` tag records it (Exif 2.32 spec, section 4.6.4, tag 0x0112).
///
/// A camera stores every frame in the sensor's landscape layout and records here how
/// it was held, so a portrait frame needs a quarter turn to be shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Orientation {
    /// Shown as stored (1).
    #[default]
    Upright,
    /// Mirrored left to right (2).
    MirroredHorizontally,
    /// Turned half a turn (3).
    UpsideDown,
    /// Mirrored top to bottom (4).
    MirroredVertically,
    /// Mirrored across the top-left to bottom-right diagonal (5).
    Transposed,
    /// Needs a quarter turn clockwise (6), e.g. shot with the grip up.
    TurnedLeft,
    /// Mirrored across the top-right to bottom-left diagonal (7).
    Transversed,
    /// Needs a quarter turn counter-clockwise (8), e.g. shot with the grip down.
    TurnedRight,
}

impl Orientation {
    /// The orientation an Exif `Orientation` value names, or `None` for a value
    /// outside 1 to 8.
    pub fn from_exif(value: u16) -> Option<Self> {
        match value {
            1 => Some(Self::Upright),
            2 => Some(Self::MirroredHorizontally),
            3 => Some(Self::UpsideDown),
            4 => Some(Self::MirroredVertically),
            5 => Some(Self::Transposed),
            6 => Some(Self::TurnedLeft),
            7 => Some(Self::Transversed),
            8 => Some(Self::TurnedRight),
            _ => None,
        }
    }

    /// The Exif `Orientation` value of this orientation, from 1 to 8.
    pub fn to_exif(self) -> u16 {
        match self {
            Self::Upright => 1,
            Self::MirroredHorizontally => 2,
            Self::UpsideDown => 3,
            Self::MirroredVertically => 4,
            Self::Transposed => 5,
            Self::TurnedLeft => 6,
            Self::Transversed => 7,
            Self::TurnedRight => 8,
        }
    }

    /// Whether showing the image upright swaps its width and height.
    pub fn swaps_sides(self) -> bool {
        matches!(
            self,
            Self::Transposed | Self::TurnedLeft | Self::Transversed | Self::TurnedRight
        )
    }

    /// The size of a `stored` image once shown upright.
    pub fn upright_size(self, stored: ImageSize) -> ImageSize {
        if self.swaps_sides() {
            ImageSize::new(stored.height, stored.width)
        } else {
            stored
        }
    }

    /// The point of the `stored` image that shows at (`x`, `y`) of the upright one. Points
    /// are measured in pixels from the top-left corner, so pixel centres lie at halves.
    pub fn stored_point(self, x: f32, y: f32, stored: ImageSize) -> (f32, f32) {
        let (width, height) = (stored.width as f32, stored.height as f32);
        match self {
            Self::Upright => (x, y),
            Self::MirroredHorizontally => (width - x, y),
            Self::UpsideDown => (width - x, height - y),
            Self::MirroredVertically => (x, height - y),
            Self::Transposed => (y, x),
            Self::TurnedLeft => (y, height - x),
            Self::Transversed => (width - y, height - x),
            Self::TurnedRight => (width - y, x),
        }
    }

    /// The point of the upright image that shows the point (`x`, `y`) of the `stored` one:
    /// the inverse of [`Orientation::stored_point`].
    pub fn upright_point(self, x: f32, y: f32, stored: ImageSize) -> (f32, f32) {
        // Undoing a quarter turn is turning the other way; the rest undo themselves.
        let inverse = match self {
            Self::TurnedLeft => Self::TurnedRight,
            Self::TurnedRight => Self::TurnedLeft,
            other => other,
        };
        inverse.stored_point(x, y, self.upright_size(stored))
    }

    /// The stored pixel that shows at column `x`, row `y` of the upright image, for
    /// an image stored `stored` pixels large.
    pub(crate) fn stored_pixel(self, x: u32, y: u32, stored: ImageSize) -> (u32, u32) {
        let last_x = stored.width.saturating_sub(1);
        let last_y = stored.height.saturating_sub(1);
        match self {
            Self::Upright => (x, y),
            Self::MirroredHorizontally => (last_x - x, y),
            Self::UpsideDown => (last_x - x, last_y - y),
            Self::MirroredVertically => (x, last_y - y),
            Self::Transposed => (y, x),
            Self::TurnedLeft => (y, last_y - x),
            Self::Transversed => (last_x - y, last_y - x),
            Self::TurnedRight => (last_x - y, x),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 3 × 2 image with pixels numbered row by row:
    /// ```text
    /// 0 1 2
    /// 3 4 5
    /// ```
    const STORED: ImageSize = ImageSize::new(3, 2);

    /// The numbers of `orientation`'s upright image, row by row.
    fn upright(orientation: Orientation) -> Vec<Vec<u32>> {
        let size = orientation.upright_size(STORED);
        (0..size.height)
            .map(|y| {
                (0..size.width)
                    .map(|x| {
                        let (stored_x, stored_y) = orientation.stored_pixel(x, y, STORED);
                        stored_y * STORED.width + stored_x
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn quarter_turns_match_exif() {
        // Exif 6: the stored top row becomes the right column.
        assert_eq!(upright(Orientation::TurnedLeft), [[3, 0], [4, 1], [5, 2]]);
        // Exif 8: the stored top row becomes the left column, read bottom to top.
        assert_eq!(upright(Orientation::TurnedRight), [[2, 5], [1, 4], [0, 3]]);
    }

    #[test]
    fn half_turn_and_mirrors() {
        assert_eq!(upright(Orientation::UpsideDown), [[5, 4, 3], [2, 1, 0]]);
        assert_eq!(
            upright(Orientation::MirroredHorizontally),
            [[2, 1, 0], [5, 4, 3]]
        );
        assert_eq!(
            upright(Orientation::MirroredVertically),
            [[3, 4, 5], [0, 1, 2]]
        );
        assert_eq!(upright(Orientation::Transposed), [[0, 3], [1, 4], [2, 5]]);
        assert_eq!(upright(Orientation::Transversed), [[5, 2], [4, 1], [3, 0]]);
    }

    #[test]
    fn stored_points_agree_with_stored_pixels() {
        for value in 1..=8 {
            let orientation = Orientation::from_exif(value).expect("1 to 8 are valid");
            let size = orientation.upright_size(STORED);
            for (x, y) in [(0, 0), (size.width - 1, 0), (0, size.height - 1)] {
                let pixel = orientation.stored_pixel(x, y, STORED);
                let centre = |edge: u32| edge as f32 + 0.5;
                assert_eq!(
                    orientation.stored_point(centre(x), centre(y), STORED),
                    (centre(pixel.0), centre(pixel.1)),
                    "{orientation:?} at ({x}, {y})"
                );
                assert_eq!(
                    orientation.upright_point(centre(pixel.0), centre(pixel.1), STORED),
                    (centre(x), centre(y)),
                    "{orientation:?} back to ({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn exif_values_round_trip() {
        for value in 1..=8 {
            let orientation = Orientation::from_exif(value);
            assert_eq!(orientation.map(Orientation::to_exif), Some(value));
        }
        assert_eq!(Orientation::from_exif(0), None);
        assert_eq!(Orientation::from_exif(9), None);
    }
}
