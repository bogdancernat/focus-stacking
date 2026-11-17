//! The grip in the gap beside a side panel: dragging it changes the panel's width.
//!
//! egui's own panel resizing draws a full-height line along the edge. Floating glass
//! panels get a small pill in the middle of the gap instead, shown on hover.

use eframe::egui;
use egui::{Area, CornerRadius, CursorIcon, Id, Order, Rangef, Rect, Sense, Vec2};

use crate::ui::theme;

/// Size of the pill shown while the grip is hovered or dragged.
const PILL_SIZE: Vec2 = Vec2::new(4.0, 36.0);

/// Fully rounded ends for [`PILL_SIZE`].
const PILL_CORNER_RADIUS: CornerRadius = CornerRadius::same(2);

/// Which window edge a side panel floats along.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// A side panel's width, remembered between runs, and the grip that changes it.
pub struct SideGrip {
    side: Side,
    id: Id,
}

impl SideGrip {
    pub fn new(side: Side, id_salt: &str) -> Self {
        Self {
            side,
            id: Id::unique((id_salt, "grip")),
        }
    }

    /// The panel's outer width: the one the user last dragged it to, or the default.
    pub fn width(&self, ui: &egui::Ui) -> f32 {
        let stored = ui.data_mut(|data| data.get_persisted::<f32>(self.id));
        stored.unwrap_or(theme::SIDE_PANEL_WIDTH)
    }

    /// Shows the grip in the gap beside `pane`, the panel's glass, and remembers the
    /// width the user drags it to.
    pub fn show(&self, ui: &egui::Ui, pane: Rect) {
        let zone = self.zone(pane);
        // A layer above the canvas, so the viewer's own dragging can't take the gap.
        let response = Area::new(self.id)
            .order(Order::Middle)
            .fixed_pos(zone.min)
            .movable(false)
            .fade_in(false)
            .show(ui.ctx(), |ui| {
                let (_, response) = ui.allocate_exact_size(zone.size(), Sense::drag());
                let active = response.hovered() || response.dragged();
                let opacity = ui.ctx().animate_bool(self.id, active);
                if opacity > 0.0 {
                    let pill = Rect::from_center_size(zone.center(), PILL_SIZE);
                    let color = theme::palette(ui.ctx()).grip.gamma_multiply(opacity);
                    ui.painter().rect_filled(pill, PILL_CORNER_RADIUS, color);
                }
                response
            })
            .inner;

        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        if response.dragged() {
            let delta = match self.side {
                Side::Left => response.drag_delta().x,
                Side::Right => -response.drag_delta().x,
            };
            let range = &theme::SIDE_PANEL_WIDTH_RANGE;
            let width = (self.width(ui) + delta).clamp(*range.start(), *range.end());
            ui.data_mut(|data| data.insert_persisted(self.id, width));
        }
    }

    /// The gap between the panel's glass and whatever floats beside it.
    fn zone(&self, pane: Rect) -> Rect {
        let gap = 2.0 * f32::from(theme::FLOAT_MARGIN);
        let x_range = match self.side {
            Side::Left => Rangef::new(pane.right(), pane.right() + gap),
            Side::Right => Rangef::new(pane.left() - gap, pane.left()),
        };
        Rect::from_x_y_ranges(x_range, pane.y_range())
    }
}
