//! Painting on the viewer's image: following the pointer, and the brush's outline.

use eframe::egui;
use egui::{Color32, CursorIcon, PointerButton, Pos2, Rect, Response, Stroke};
use stack_core::Brush;

/// The outline's line, and the darker one around it that keeps it visible on white.
const OUTLINE: Stroke = Stroke {
    width: 1.0,
    color: Color32::WHITE,
};
const OUTLINE_SHADE: Stroke = Stroke {
    width: 3.0,
    color: Color32::from_black_alpha(110),
};

/// The inner circle, where a soft brush starts to fade.
const CORE_OUTLINE: Stroke = Stroke {
    width: 1.0,
    color: Color32::from_rgba_premultiplied(90, 90, 90, 90),
};

/// Whether the brush can paint now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrushState {
    Ready,
    /// The frame to copy from is still loading.
    Waiting,
}

/// Whether the user still holds the brush down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrushContact {
    Down,
    Lifted,
}

/// What the user did on the image while retouching, at points in its texture
/// coordinates, which leave `0..=1` outside it.
#[derive(Debug, Clone, PartialEq)]
pub enum CanvasGesture {
    /// Copy from the frame sharpest there.
    PickSource(Pos2),
    /// Move the brush, sized in image pixels, through these points.
    Paint {
        brush: Brush,
        points: Vec<Pos2>,
        contact: BrushContact,
    },
}

/// Follows the pointer over the image at `image_rect`, which `response` is for, with
/// `brush` sized in image pixels.
pub fn gesture(
    ui: &egui::Ui,
    response: &Response,
    image_rect: Rect,
    brush: Brush,
    state: BrushState,
) -> Option<CanvasGesture> {
    let to_image = |pointer: Pos2| ((pointer - image_rect.min) / image_rect.size()).to_pos2();
    let pointer = response.interact_pointer_pos()?;
    if ui.input(|input| input.modifiers.alt) {
        return response
            .drag_started()
            .then(|| CanvasGesture::PickSource(to_image(pointer)));
    }
    let lifted = response.drag_stopped_by(PointerButton::Primary);
    if state == BrushState::Waiting || !(response.dragged_by(PointerButton::Primary) || lifted) {
        return None;
    }
    let mut points = Vec::new();
    if response.drag_started() {
        // The moves before the press belong to no stroke.
        points.extend(ui.input(|input| input.pointer.press_origin()));
    } else {
        // Every move since the last frame, so a fast stroke stays round.
        ui.input(|input| {
            for event in &input.events {
                if let egui::Event::PointerMoved(position) = event {
                    points.push(*position);
                }
            }
        });
    }
    points.push(pointer);
    Some(CanvasGesture::Paint {
        brush,
        points: points.into_iter().map(to_image).collect(),
        contact: if lifted {
            BrushContact::Lifted
        } else {
            BrushContact::Down
        },
    })
}

/// Where the brush is over the image, if it could paint there now.
pub fn resting_place(ui: &egui::Ui, response: &Response, state: BrushState) -> Option<Pos2> {
    if !response.hovered() || state == BrushState::Waiting {
        return None;
    }
    ui.input(|input| input.pointer.hover_pos().filter(|_| !input.modifiers.alt))
}

/// Shows `brush` around the pointer in place of the system's cursor, on an image drawn
/// with `points_per_pixel` screen points per image pixel.
pub fn show_cursor(
    ui: &egui::Ui,
    response: &Response,
    brush: Brush,
    points_per_pixel: f32,
    state: BrushState,
) {
    if !response.hovered() {
        return;
    }
    if state == BrushState::Waiting {
        ui.ctx().set_cursor_icon(CursorIcon::Progress);
        return;
    }
    if ui.input(|input| input.modifiers.alt) {
        ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        return;
    }
    let Some(pointer) = ui.input(|input| input.pointer.hover_pos()) else {
        return;
    };
    ui.ctx().set_cursor_icon(CursorIcon::None);
    let painter = ui.painter_at(response.rect);
    let radius = brush.radius * points_per_pixel;
    painter.circle_stroke(pointer, radius, OUTLINE_SHADE);
    painter.circle_stroke(pointer, radius, OUTLINE);
    painter.circle_stroke(pointer, radius * (1.0 - brush.softness), CORE_OUTLINE);
    // Marks the middle, which a small brush's outline can't be told from.
    painter.circle_filled(pointer, 1.0, Color32::WHITE);
}
