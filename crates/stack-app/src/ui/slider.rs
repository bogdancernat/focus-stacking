//! A horizontal slider with a solid round thumb, filling the available width.
//!
//! egui's own slider fills its thumb with the rail's color, so at rest the
//! thumb reads as a hollow ring. This one draws the value only; put its label
//! and number next to it.

use std::ops::RangeInclusive;

use eframe::egui;
use egui::emath::Numeric;
use egui::{Pos2, Rect, Response, Sense, Ui, Vec2, Widget};

use crate::ui::theme;

/// Thumb radius at rest, in points.
const THUMB_RADIUS: f32 = 7.0;
/// Thumb radius while hovered or dragged, as feedback that it can be grabbed.
const THUMB_RADIUS_ACTIVE: f32 = 8.0;
/// Thickness of the rail the thumb slides along.
const RAIL_HEIGHT: f32 = 4.0;

/// Edits `value` within `range` by dragging or clicking. Integer types snap to whole numbers.
pub struct Slider<'a, N: Numeric> {
    value: &'a mut N,
    range: RangeInclusive<N>,
}

impl<'a, N: Numeric> Slider<'a, N> {
    pub fn new(value: &'a mut N, range: RangeInclusive<N>) -> Self {
        Self { value, range }
    }

    /// Where the value sits in the range, from 0 (start) to 1 (end).
    fn fraction(&self) -> f32 {
        let (start, end) = self.bounds();
        if end <= start {
            return 0.0;
        }
        let fraction = (self.value.to_f64() - start) / (end - start);
        fraction.clamp(0.0, 1.0) as f32
    }

    fn set_fraction(&mut self, fraction: f32) {
        let (start, end) = self.bounds();
        let raw = egui::lerp(start..=end, f64::from(fraction));
        let snapped = if N::INTEGRAL { raw.round() } else { raw };
        *self.value = N::from_f64(snapped);
    }

    fn bounds(&self) -> (f64, f64) {
        (self.range.start().to_f64(), self.range.end().to_f64())
    }
}

impl<N: Numeric> Widget for Slider<'_, N> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let size = Vec2::new(ui.available_width(), ui.spacing().interact_size.y);
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let track = rect.x_range().shrink(THUMB_RADIUS_ACTIVE);

        if let Some(pointer) = response.interact_pointer_pos() {
            let previous = self.value.to_f64();
            self.set_fraction(egui::remap_clamp(pointer.x, track, 0.0..=1.0));
            if self.value.to_f64() != previous {
                response.mark_changed();
            }
        }

        let thumb_x = egui::lerp(track, self.fraction());
        let thumb_radius = if response.hovered() || response.dragged() {
            THUMB_RADIUS_ACTIVE
        } else {
            THUMB_RADIUS
        };
        paint(ui, rect, thumb_x, thumb_radius);
        response
    }
}

fn paint(ui: &Ui, rect: Rect, thumb_x: f32, radius: f32) {
    let painter = ui.painter();
    let center = Pos2::new(thumb_x, rect.center().y);
    let rail_y = egui::Rangef::point(center.y).expand(RAIL_HEIGHT / 2.0);
    let rail_corner = RAIL_HEIGHT / 2.0;

    // The rail stops at the thumb's edge instead of running under it: a
    // disabled slider is drawn semi-transparent, and the rail would show
    // through the thumb.
    let filled = Rect::from_x_y_ranges(rect.left()..=thumb_x - radius, rail_y);
    let empty = Rect::from_x_y_ranges(thumb_x + radius..=rect.right(), rail_y);
    if filled.is_positive() {
        painter.rect_filled(filled, rail_corner, theme::ACCENT);
    }
    if empty.is_positive() {
        painter.rect_filled(empty, rail_corner, theme::SLIDER_RAIL);
    }
    painter.circle_filled(center, radius, theme::SLIDER_THUMB);
}
