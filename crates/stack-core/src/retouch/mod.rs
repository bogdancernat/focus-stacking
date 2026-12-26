//! Retouching a stacked result: brush strokes that copy pixels from a frame lined up
//! with it, kept apart from the result.

mod brush;
mod history;
mod retouch_canvas;
mod retouched_tiles;
mod stroke;
mod tile;

pub use brush::Brush;
pub use retouch_canvas::{ChangedArea, RetouchCanvas, StrokeSource};
pub use stroke::StrokePoint;
