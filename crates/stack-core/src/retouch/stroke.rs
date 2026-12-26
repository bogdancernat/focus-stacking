//! The path of one brush stroke, and how near it comes to the pixels around it.

use super::brush::Brush;
use super::retouched_tiles::row_in;
use crate::raster::{LinearImage, PixelRect};

/// Points nearer to the last one than this share of the brush's radius are left out:
/// the stroke looks the same without them.
const MIN_POINT_DISTANCE: f32 = 0.05;

/// A point of a stroke, in pixels of the result. Pixel (x, y) is centred at
/// (x + 0.5, y + 0.5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrokePoint {
    /// Distance from the left edge.
    pub x: f32,
    /// Distance from the top edge.
    pub y: f32,
}

/// One pass of the brush, from pressing down to lifting off.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stroke {
    pub(super) brush: Brush,
    /// Where the brush's centre is now.
    last: Option<StrokePoint>,
}

/// A straight piece of a stroke's path. The first piece has no length: a dab.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Segment {
    pub(super) from: StrokePoint,
    pub(super) to: StrokePoint,
}

impl Stroke {
    /// A stroke of `brush` that hasn't touched anything yet.
    pub(super) fn new(brush: Brush) -> Self {
        Self { brush, last: None }
    }

    /// Moves the brush to `point`. Returns the piece this adds to the path, or `None` if
    /// the brush barely moved.
    pub(super) fn move_to(&mut self, point: StrokePoint) -> Option<Segment> {
        let from = self.last.unwrap_or(point);
        let segment = Segment { from, to: point };
        let least = self.brush.radius * MIN_POINT_DISTANCE;
        if self.last.is_some() && segment.squared_length() < least * least {
            return None;
        }
        self.last = Some(point);
        Some(segment)
    }
}

impl Segment {
    fn squared_length(&self) -> f32 {
        let (x, y) = (self.to.x - self.from.x, self.to.y - self.from.y);
        x * x + y * y
    }

    /// The squared distance from the point (`x`, `y`) to the nearest point of the piece.
    fn squared_distance(&self, x: f32, y: f32) -> f32 {
        let (along_x, along_y) = (self.to.x - self.from.x, self.to.y - self.from.y);
        let (to_x, to_y) = (x - self.from.x, y - self.from.y);
        let squared_length = self.squared_length();
        // How far along the piece the nearest point is, from 0 to 1.
        let position = if squared_length > 0.0 {
            ((to_x * along_x + to_y * along_y) / squared_length).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (away_x, away_y) = (to_x - position * along_x, to_y - position * along_y);
        away_x * away_x + away_y * away_y
    }
}

/// How near a stroke comes to each pixel of a tile. Kept while the stroke is painted, so
/// moving the brush on costs the same however long the stroke is.
pub(super) struct StrokeReach {
    area: PixelRect,
    /// Squared distances, row by row. Infinite where the stroke hasn't been measured.
    nearest: Vec<f32>,
}

impl StrokeReach {
    /// A stroke that hasn't come near the tile that covers `area`.
    pub(super) fn none(area: PixelRect) -> Self {
        Self {
            area,
            nearest: vec![f32::INFINITY; area.size.pixel_count()],
        }
    }

    /// Adds `segment` to the stroke.
    pub(super) fn add(&mut self, segment: &Segment) {
        let rows = self.nearest.chunks_exact_mut(self.area.size.row_len());
        for (row, y) in rows.zip(self.area.y..) {
            for (nearest, x) in row.iter_mut().zip(self.area.x..) {
                let distance = segment.squared_distance(x as f32 + 0.5, y as f32 + 0.5);
                *nearest = nearest.min(distance);
            }
        }
    }

    /// Blends `source` into `pixels`, the tile's own, wherever a stroke of `brush` covers
    /// them. Returns whether it covers any.
    ///
    /// Where a stroke crosses itself only the nearest part counts, so its strength is even.
    pub(super) fn blend(&self, brush: Brush, source: &LinearImage, pixels: &mut [f32]) -> bool {
        let row_len = self.area.size.row_len();
        let mut covered = false;
        let rows = pixels.chunks_exact_mut(row_len * LinearImage::CHANNELS);
        for ((target, nearest), row) in rows.zip(self.nearest.chunks_exact(row_len)).zip(0..) {
            let source = &source.pixels()[row_in(source.size(), self.area, row)];
            let (target, _) = target.as_chunks_mut::<{ LinearImage::CHANNELS }>();
            let (source, _) = source.as_chunks::<{ LinearImage::CHANNELS }>();
            for ((target, source), nearest) in target.iter_mut().zip(source).zip(nearest) {
                let coverage = brush.coverage(nearest.sqrt());
                if coverage > 0.0 {
                    covered = true;
                    for (value, source) in target.iter_mut().zip(source) {
                        *value += coverage * (source - *value);
                    }
                }
            }
        }
        covered
    }
}
