//! Where the viewer draws its image: placed by the viewport, zoomed by scrolling or
//! pinching, and panned by dragging. While retouching, dragging paints instead.

use eframe::egui;
use egui::{Color32, CursorIcon, Key, Painter, Pos2, Rect, Sense, TextureHandle, TextureId};

use crate::brush_settings::BrushSettings;
use crate::retouch_overlays::Overlay;
use crate::ui::brush_canvas::{self, BrushState, CanvasGesture};
use crate::ui::brush_preview;
use crate::ui::glass::PlacedImage;
use crate::ui::theme;
use crate::ui::viewer_toolbar::ZoomPreset;
use crate::ui::viewport::Viewport;
use crate::viewer_look::ViewerLook;
use crate::viewer_texture::{Backdrop, ViewerTexture};

/// Scrolling zooms by e to the power of this per point: 100 points zoom about 1.65×.
const ZOOM_PER_SCROLL_POINT: f32 = 0.005;

/// What dragging on the image does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CanvasTool {
    /// Moves the image.
    Pan,
    /// Paints with this brush, or moves the image while Space is held. Shows the frame
    /// it copies from, if any, inside the brush.
    Brush(BrushSettings, BrushState, Option<TextureId>),
}

/// Where images are drawn, a zoom preset picked this frame, still to apply, and the
/// look images are shown in.
pub struct ViewerCanvas<'a> {
    pub viewport: &'a mut Viewport,
    pub preset: Option<ZoomPreset>,
    pub look: ViewerLook,
    pub tool: CanvasTool,
    /// Drawn over the image, from the bottom up.
    pub overlays: [Option<Overlay>; 2],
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
        // A stroke keeps the brush it started with, which zooming would change.
        let painting = response.dragged() && matches!(self.tool, CanvasTool::Brush(..));
        if response.hovered() && !painting {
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
        let brush = match self.tool {
            CanvasTool::Brush(brush, state, preview)
                if !ui.input(|input| input.key_down(Key::Space)) =>
            {
                Some((brush, state, preview))
            }
            CanvasTool::Brush(..) | CanvasTool::Pan => None,
        };
        if let Some((settings, state, preview)) = brush {
            let rect = self.viewport.image_rect(image_size, slot);
            let scale = rect.width() / image_size.x;
            let brush = settings.on_image(scale);
            self.gesture = brush_canvas::gesture(ui, &response, rect, brush, state);
            self.paint_overlays(&ui.painter_at(area), rect);
            // Under a stroke, the frame is there already.
            if let Some(texture) = preview
                && !response.dragged()
                && let Some(pointer) = brush_canvas::resting_place(ui, &response, state)
            {
                brush_preview::paint(&ui.painter_at(area), texture, rect, pointer, brush, scale);
            }
            brush_canvas::show_cursor(ui, &response, brush, scale, state);
        } else if response.dragged() {
            *self.viewport = self
                .viewport
                .panned(response.drag_delta(), image_size, slot);
        }
        if brush.is_none() && matches!(self.viewport, Viewport::Zoomed { .. }) {
            let cursor = if response.dragged() {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            };
            response.on_hover_cursor(cursor);
        }

        let rect = self.viewport.image_rect(image_size, slot);
        if brush.is_none() {
            self.paint_overlays(&ui.painter_at(area), rect);
        }
        PlacedImage {
            texture: texture.id(),
            rect,
            backdrop: backdrop.map(|backdrop| backdrop.placed(rect)),
        }
    }

    /// Draws the overlays over the image at `rect`.
    fn paint_overlays(&self, painter: &Painter, rect: Rect) {
        let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        for overlay in self.overlays.iter().flatten() {
            let tint = Color32::WHITE.gamma_multiply(overlay.opacity);
            painter.image(overlay.texture, rect, whole, tint);
        }
    }
}
