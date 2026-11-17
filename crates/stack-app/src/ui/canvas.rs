//! The canvas behind the image: a plain fill, ruled as graph paper in the light theme.
//!
//! The grid starts at the window's top-left corner and stays put while the image pans
//! and zooms over it, like a print laid on a cutting mat.

use eframe::egui;
use egui::emath::GuiRounding;
use egui::{Rangef, Rect, Shape, Stroke};

use crate::ui::theme::{self, GridLines, Palette};

/// How strongly a grid line is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Weight {
    Fine,
    Major,
}

impl Weight {
    /// The weight of the `index`th line from the window's edge.
    fn of(index: usize) -> Self {
        if index.is_multiple_of(theme::GRID_MAJOR_EVERY) {
            Self::Major
        } else {
            Self::Fine
        }
    }
}

/// The canvas filling `window`, in `palette`'s colors.
pub fn shapes(window: Rect, palette: &Palette, pixels_per_point: f32) -> Vec<Shape> {
    let mut shapes = vec![Shape::rect_filled(window, 0, palette.canvas)];
    if let Some(lines) = palette.canvas_grid {
        grid(&mut shapes, window, lines, pixels_per_point);
    }
    shapes
}

/// Adds graph-paper lines across `window` to `shapes`, each one physical pixel wide.
fn grid(shapes: &mut Vec<Shape>, window: Rect, lines: GridLines, pixels_per_point: f32) {
    let width = 1.0 / pixels_per_point;
    // Major lines go last, so they run unbroken over the fine lines they cross.
    for (weight, color) in [(Weight::Fine, lines.fine), (Weight::Major, lines.major)] {
        let stroke = Stroke::new(width, color);
        for x in positions(window.x_range(), weight, pixels_per_point) {
            shapes.push(Shape::vline(x, window.y_range(), stroke));
        }
        for y in positions(window.y_range(), weight, pixels_per_point) {
            shapes.push(Shape::hline(window.x_range(), y, stroke));
        }
    }
}

/// Where the lines of `weight` cross `range`, centred on physical pixels so they stay crisp.
fn positions(range: Rangef, weight: Weight, pixels_per_point: f32) -> impl Iterator<Item = f32> {
    (0_usize..)
        .map(move |index| (index, range.min + index as f32 * theme::GRID_SPACING))
        .take_while(move |&(_, at)| at <= range.max)
        .filter(move |&(index, _)| Weight::of(index) == weight)
        .map(move |(_, at)| at.round_to_pixel_center(pixels_per_point))
}
