//! Retouching a stacked result: brush strokes that copy pixels from another image
//! lined up with it.

mod brush;
mod stroke;

pub use brush::Brush;
pub use stroke::{Stroke, StrokePoint, StrokeSource};
