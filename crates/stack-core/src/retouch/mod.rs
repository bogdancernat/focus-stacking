//! Retouching a stacked result: brush strokes that copy pixels from a frame lined up
//! with it, kept apart from the result.

mod active_stroke;
mod brush;
mod changed_cells;
mod history;
mod retouch_canvas;
mod retouched_tiles;
mod stroke;
mod tile;

pub use brush::Brush;
pub use changed_cells::ChangedCells;
pub use retouch_canvas::{ChangedArea, RetouchCanvas, StrokeSource};
pub use retouched_tiles::RetouchedTiles;
pub use stroke::StrokePoint;
pub(crate) use tile::TileIndex;
