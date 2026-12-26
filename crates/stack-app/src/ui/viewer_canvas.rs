//! Where the viewer draws its image: placed by the viewport, zoomed by scrolling or
//! pinching, and panned by dragging.

use eframe::egui;
use egui::{CursorIcon, Pos2, Sense, TextureHandle};

use crate::ui::glass::PlacedImage;
use crate::ui::theme;
use crate::ui::viewer_toolbar::ZoomPreset;
use crate::ui::viewport::Viewport;
use crate::viewer_look::ViewerLook;
use crate::viewer_texture::{Backdrop, ViewerTexture};

/// Scrolling zooms by e to the power of this per point: 100 points zoom about 1.65×.
const ZOOM_PER_SCROLL_POINT: f32 = 0.005;

/// What dragging on the image does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanvasTool {
    /// Moves the image.
    Pan,
    /// Moves the image, and Option-click picks a source frame.
    Retouch,
}

/// What the user did on the image while retouching, at a point in its texture
/// coordinates.
#[derive(Debug, Clone, PartialEq)]
pub enum CanvasGesture {
    /// Copy from the frame sharpest there.
    PickSource(Pos2),
}

/// Where images are drawn, a zoom preset picked this frame, still to apply, and the
/// look images are shown in.
pub struct ViewerCanvas<'a> {
    pub viewport: &'a mut Viewport,
    pub preset: Option<ZoomPreset>,
    pub look: ViewerLook,
    pub tool: CanvasTool,
    /// What the user did with the tool this frame.
    pub gesture: Option<CanvasGesture>,
}

impl ViewerCanvas<'_> {
    /// Places the shown look of `texture` and its blurred copy in the remaining space.
    pub fn place(&mut self, ui: &mut egui::Ui, texture: &ViewerTexture) -> PlacedImage {
        let layer = texture.shown(self.look);
        self.place_texture(ui, &layer.image, Some(&layer.backdrop))
    }

    /// Places `texture` in the remaining space, zooming on scroll or pinch and panning
    /// on drag. Panels show `backdrop` where they cover it, or the bare canvas without one.
    pub fn place_texture(
        &mut self,
        ui: &mut egui::Ui,
        texture: &TextureHandle,
        backdrop: Option<&Backdrop>,
    ) -> PlacedImage {
        let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
        // A fitted image keeps a margin; a zoomed one may fill the whole area.
        let slot = area.shrink(f32::from(theme::PANEL_PADDING));
        let image_size = texture.size_vec2();
        let pixels_per_point = ui.ctx().pixels_per_point();

        *self.viewport = match self.preset.take() {
            Some(ZoomPreset::Fit) => Viewport::Fit,
            Some(ZoomPreset::ActualPixels) => {
                self.viewport.actual_pixels(image_size, pixels_per_point)
            }
            None => *self.viewport,
        };
        if response.hovered() {
            let (scroll, pinch, pointer) = ui.input(|input| {
                let scroll = input.smooth_scroll_delta.y;
                (scroll, input.zoom_delta(), input.pointer.hover_pos())
            });
            let factor = pinch * (scroll * ZOOM_PER_SCROLL_POINT).exp();
            if let Some(anchor) = pointer
                && factor != 1.0
            {
                *self.viewport =
                    self.viewport
                        .zoomed(factor, anchor, image_size, slot, pixels_per_point);
            }
        }
        let started = response.drag_started();
        let pointer = response.interact_pointer_pos();
        if response.dragged() {
            *self.viewport = self
                .viewport
                .panned(response.drag_delta(), image_size, slot);
        }
        if matches!(self.viewport, Viewport::Zoomed { .. }) {
            let cursor = if response.dragged() {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            };
            response.on_hover_cursor(cursor);
        }

        let rect = self.viewport.image_rect(image_size, slot);
        if self.tool == CanvasTool::Retouch
            && started
            && ui.input(|input| input.modifiers.alt)
            && let Some(pointer) = pointer
        {
            let point = ((pointer - rect.min) / rect.size()).to_pos2();
            self.gesture = Some(CanvasGesture::PickSource(point));
        }
        PlacedImage {
            texture: texture.id(),
            rect,
            backdrop: backdrop.map(|backdrop| backdrop.placed(rect)),
        }
    }
}
