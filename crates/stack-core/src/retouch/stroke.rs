//! One brush stroke, and blending it into an image.

use std::ops::Range;

use rayon::iter::{IndexedParallelIterator, ParallelIterator};
use rayon::slice::{ParallelSlice, ParallelSliceMut};

use super::brush::Brush;
use crate::raster::LinearImage;

/// A point of a stroke, in pixels of the result. Pixel (x, y) is centred at
/// (x + 0.5, y + 0.5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrokePoint {
    /// Distance from the left edge.
    pub x: f32,
    /// Distance from the top edge.
    pub y: f32,
}

/// Where a stroke's pixels come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StrokeSource {
    /// A stacked frame, by index as the depth map numbers them.
    Frame(usize),
    /// The untouched result: the stroke erases earlier ones.
    Result,
}

/// One pass of the brush, from pressing down to lifting off.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    /// Where its pixels come from.
    pub source: StrokeSource,
    /// The brush it was made with.
    pub brush: Brush,
    /// The path of the brush's centre. A single point is a dab.
    pub points: Vec<StrokePoint>,
}

impl Stroke {
    /// Blends `source`, the image that [`Stroke::source`] names, into `canvas` wherever
    /// the stroke covers it. Only touches the pixels around the stroke.
    ///
    /// A stroke that crosses itself doesn't cover more there, so its strength is even.
    ///
    /// # Panics
    ///
    /// Panics if the images differ in size, which is a bug in the caller.
    pub fn blend(&self, source: &LinearImage, canvas: &mut LinearImage) {
        let size = canvas.size();
        assert_eq!(
            source.size(),
            size,
            "a stroke's source must match the canvas's size"
        );
        let rows = self.rows(size.height);
        let row_len = size.row_len() * LinearImage::CHANNELS;
        if rows.is_empty() || row_len == 0 {
            return;
        }
        let values = rows.start * row_len..rows.end * row_len;
        canvas.pixels_mut()[values.clone()]
            .par_chunks_exact_mut(row_len)
            .zip(source.pixels()[values].par_chunks_exact(row_len))
            .enumerate()
            .for_each(|(offset, (canvas_row, source_row))| {
                self.blend_row(rows.start + offset, source_row, canvas_row);
            });
    }

    /// Blends row `y` of the source into the same row of the canvas.
    fn blend_row(&self, y: usize, source: &[f32], canvas: &mut [f32]) {
        let width = canvas.len() / LinearImage::CHANNELS;
        let centre_y = y as f32 + 0.5;
        // Squared distance from each pixel to the nearest part of the stroke.
        let mut nearest = vec![f32::INFINITY; width];
        for (start, end) in self.segments() {
            let (top, bottom) = (start.y.min(end.y), start.y.max(end.y));
            if !(top - self.brush.radius..=bottom + self.brush.radius).contains(&centre_y) {
                continue;
            }
            let columns = self.reach(start.x.min(end.x), start.x.max(end.x), width);
            for (nearest, x) in nearest[columns.clone()].iter_mut().zip(columns) {
                let pixel = StrokePoint {
                    x: x as f32 + 0.5,
                    y: centre_y,
                };
                *nearest = nearest.min(squared_distance(pixel, start, end));
            }
        }

        let canvas_pixels = canvas.as_chunks_mut::<{ LinearImage::CHANNELS }>().0;
        let source_pixels = source.as_chunks::<{ LinearImage::CHANNELS }>().0;
        for ((canvas, source), nearest) in canvas_pixels.iter_mut().zip(source_pixels).zip(nearest)
        {
            let coverage = self.brush.coverage(nearest.sqrt());
            if coverage > 0.0 {
                for (value, source) in canvas.iter_mut().zip(source) {
                    *value += coverage * (source - *value);
                }
            }
        }
    }

    /// The straight pieces of the path. A single point is one piece of no length.
    fn segments(&self) -> impl Iterator<Item = (StrokePoint, StrokePoint)> {
        let dab = match self.points.as_slice() {
            [point] => Some((*point, *point)),
            _ => None,
        };
        let pieces = self.points.windows(2).map(|pair| (pair[0], pair[1]));
        dab.into_iter().chain(pieces)
    }

    /// The rows the stroke can touch in an image `height` pixels high.
    fn rows(&self, height: u32) -> Range<usize> {
        let top = self.points.iter().map(|point| point.y).reduce(f32::min);
        let bottom = self.points.iter().map(|point| point.y).reduce(f32::max);
        match (top, bottom) {
            (Some(top), Some(bottom)) => self.reach(top, bottom, height as usize),
            _ => 0..0,
        }
    }

    /// The pixels within the brush's radius of `low..=high` along one axis, in an image
    /// `len` pixels long that way. Empty when they all lie outside it.
    fn reach(&self, low: f32, high: f32, len: usize) -> Range<usize> {
        // Casting to an unsigned integer turns negative values into 0.
        let start = (low - self.brush.radius).floor() as usize;
        let end = (high + self.brush.radius).ceil() as usize;
        let end = end.min(len);
        start.min(end)..end
    }
}

/// The squared distance from `point` to the line between `start` and `end`.
fn squared_distance(point: StrokePoint, start: StrokePoint, end: StrokePoint) -> f32 {
    let (along_x, along_y) = (end.x - start.x, end.y - start.y);
    let (to_x, to_y) = (point.x - start.x, point.y - start.y);
    let squared_len = along_x * along_x + along_y * along_y;
    // How far along the line the closest point is, from 0 to 1.
    let position = if squared_len > 0.0 {
        ((to_x * along_x + to_y * along_y) / squared_len).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (away_x, away_y) = (to_x - position * along_x, to_y - position * along_y);
    away_x * away_x + away_y * away_y
}

#[cfg(test)]
mod tests;
