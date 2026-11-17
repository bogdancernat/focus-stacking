//! An on/off switch with its label: the label on the left, the switch on the right,
//! lit with the accent when on.

use eframe::egui;
use egui::{Align2, FontFamily, FontId, Pos2, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo};

use crate::ui::theme;

/// Size of the switch's track.
const TRACK_SIZE: Vec2 = Vec2::new(30.0, 18.0);
/// Space between the knob and the track's edge.
const KNOB_INSET: f32 = 2.0;
/// Height of the line the label and switch sit on, as tall as a value row and a bit.
const ROW_HEIGHT: f32 = 24.0;

/// Edits `on` with a click anywhere on its line.
pub struct Toggle<'a> {
    on: &'a mut bool,
    label: &'a str,
}

impl<'a> Toggle<'a> {
    pub fn new(on: &'a mut bool, label: &'a str) -> Self {
        Self { on, label }
    }
}

impl Widget for Toggle<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = Vec2::new(ui.available_width(), ROW_HEIGHT);
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
        if response.clicked() {
            *self.on = !*self.on;
            response.mark_changed();
        }
        let (on, label) = (*self.on, self.label);
        response.widget_info(|| WidgetInfo::selected(Role::CheckBox, ui.is_enabled(), on, label));

        let palette = theme::palette(ui.ctx());
        let painter = ui.painter();
        let font = FontId::new(theme::BODY_SIZE, FontFamily::Proportional);
        painter.text(
            rect.left_center(),
            Align2::LEFT_CENTER,
            label,
            font,
            palette.text,
        );

        // Slides over a few frames instead of jumping.
        let how_on = ui.ctx().animate_bool_responsive(response.id, on);
        let track = Align2::RIGHT_CENTER.align_size_within_rect(TRACK_SIZE, rect);
        let fill = palette.slider_rail.lerp_to_gamma(palette.accent, how_on);
        let radius = track.height() / 2.0;
        painter.rect_filled(track, radius, fill);
        let knob_radius = radius - KNOB_INSET;
        let knob_x = egui::lerp(track.x_range().shrink(radius), how_on);
        let knob = Pos2::new(knob_x, track.center().y);
        painter.circle_filled(knob, knob_radius, palette.slider_thumb);
        response
    }
}
