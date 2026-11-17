//! Panels that float over the viewer's canvas like frosted glass.
//!
//! The canvas fills the whole window, and a zoomed image can be panned under the panels.
//! egui cannot blur what is already drawn, but the only thing under a panel is the image
//! on the canvas, whose fine grid, if any, would blur away to the canvas's own tone. So
//! each panel paints the plain canvas and the image's blurred copy, lined up with the
//! image, under a translucent tint: the same look as blurring the screen behind it.
//!
//! Panels are laid out before the viewer places the image, so the canvas and each
//! panel's backdrop go into paint slots reserved up front, filled in by [`Glass::paint`].
//! Glass floating above the panels, such as the toast, keeps its slot on its own layer.

use eframe::egui;
use egui::epaint::RectShape;
use egui::layers::ShapeIdx;
use egui::{Color32, Frame, Margin, Painter, Pos2, Rect, Shadow, Shape, Stroke, TextureId};

use crate::ui::canvas;
use crate::ui::side_grip::{Side, SideGrip};
use crate::ui::theme::{self, Palette};
use crate::viewer_texture::PlacedBackdrop;

/// Texture coordinates that cover the whole texture.
const FULL_TEXTURE: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

/// The image the viewer placed this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedImage {
    pub texture: TextureId,
    /// Where the image is drawn, possibly reaching under the panels or off screen.
    pub rect: Rect,
    /// Its blurred copy, once it has one. Without one, panels show the plain canvas.
    pub backdrop: Option<PlacedBackdrop>,
}

/// The canvas and the glass panels over it, for one frame.
pub struct Glass {
    /// Paints anywhere in the window, on the layer the panels are on.
    painter: Painter,
    /// The whole window, which the canvas fills.
    window: Rect,
    /// Slot for the canvas: its fill, the image and the panels' shadows.
    canvas: ShapeIdx,
    panes: Vec<Pane>,
}

/// A piece of glass: its visible area, and the slot for what shows through it.
struct Pane {
    /// Paints on the layer the glass is on, which holds `slot`.
    painter: Painter,
    slot: ShapeIdx,
    rect: Rect,
}

impl Glass {
    /// Reserves the canvas below everything `ui` draws next. Call before any panel.
    pub fn new(ui: &egui::Ui) -> Self {
        let window = ui.max_rect();
        let painter = ui.painter().clone().with_clip_rect(window);
        let canvas = painter.add(Shape::Noop);
        Self {
            painter,
            window,
            canvas,
            panes: Vec::new(),
        }
    }

    /// Where to lay out the panels: the window, inset so they float clear of its edges.
    pub fn floating_area(&self) -> Rect {
        self.window - Margin::same(theme::FLOAT_MARGIN)
    }

    /// Shows `panel` as glass, with `padding` around its contents.
    /// Returns what `add_contents` returns.
    pub fn panel<R>(
        &mut self,
        ui: &mut egui::Ui,
        panel: egui::Panel,
        padding: Margin,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        self.panel_and_rect(ui, panel, padding, add_contents).0
    }

    /// Shows a side panel along `side` as glass, with a grip in the gap beside it
    /// that changes its width. Returns what `add_contents` returns.
    pub fn side_panel<R>(
        &mut self,
        ui: &mut egui::Ui,
        side: Side,
        id_salt: &str,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        let grip = SideGrip::new(side, id_salt);
        let panel = match side {
            Side::Left => egui::Panel::left(id_salt),
            Side::Right => egui::Panel::right(id_salt),
        };
        let panel = panel.exact_size(grip.width(ui));
        let (inner, pane) = self.panel_and_rect(ui, panel, theme::PANEL_MARGIN, add_contents);
        grip.show(ui, pane);
        inner
    }

    /// Shows `panel` as glass. Returns what `add_contents` returns, and the glass's rect.
    fn panel_and_rect<R>(
        &mut self,
        ui: &mut egui::Ui,
        panel: egui::Panel,
        padding: Margin,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> (R, Rect) {
        let slot = ui.painter().add(Shape::Noop);
        let palette = theme::palette(ui.ctx());
        let frame = glass_frame(palette, padding).outer_margin(Margin::same(theme::FLOAT_MARGIN));
        let response = panel
            .frame(frame)
            .show_separator_line(false)
            .show(ui, add_contents);
        let rect = response.response.rect - frame.outer_margin;
        self.add_pane(ui, slot, rect);
        (response.inner, rect)
    }

    /// Shows `add_contents` on a piece of glass laid out in `ui`, which may be on a
    /// layer above the panels, such as an [`egui::Area`]. The glass fades with `ui`.
    pub fn frame<R>(
        &mut self,
        ui: &mut egui::Ui,
        padding: Margin,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        let slot = ui.painter().add(Shape::Noop);
        let palette = theme::palette(ui.ctx());
        let response = glass_frame(palette, padding).show(ui, add_contents);
        self.add_pane(ui, slot, response.response.rect);
        response.inner
    }

    fn add_pane(&mut self, ui: &egui::Ui, slot: ShapeIdx, rect: Rect) {
        let painter = ui.painter().clone();
        self.panes.push(Pane {
            painter,
            slot,
            rect,
        });
    }

    /// Paints the canvas with `image` on it, then each panel's shadow and backdrop.
    pub fn paint(self, image: Option<PlacedImage>) {
        let palette = theme::palette(self.painter.ctx());
        let pixels_per_point = self.painter.pixels_per_point();
        let mut canvas = canvas::shapes(self.window, palette, pixels_per_point);
        if let Some(image) = image {
            let shape = Shape::image(image.texture, image.rect, FULL_TEXTURE, Color32::WHITE);
            canvas.push(shape);
        }
        let shadows = self.panes.iter().map(|pane| {
            // The shadow lies on the canvas, so it fades with its glass by hand.
            let shadow = Shadow {
                color: palette
                    .glass_shadow
                    .color
                    .gamma_multiply(pane.painter.opacity()),
                ..palette.glass_shadow
            };
            Shape::from(shadow.as_shape(pane.rect, theme::GLASS_CORNER_RADIUS))
        });
        canvas.extend(shadows);
        self.painter.set(self.canvas, Shape::Vec(canvas));

        let backdrop = image.and_then(|image| image.backdrop);
        for pane in &self.panes {
            pane.painter
                .set(pane.slot, backdrop_shape(palette, pane.rect, backdrop));
        }
    }
}

/// Outer size of a panel whose glass is `visible` points across.
pub fn outer_size(visible: f32) -> f32 {
    visible + 2.0 * f32::from(theme::FLOAT_MARGIN)
}

/// A frame that looks like glass, with `padding` around its contents.
fn glass_frame(palette: &Palette, padding: Margin) -> Frame {
    Frame::new()
        .inner_margin(padding)
        .fill(palette.glass_tint)
        .stroke(Stroke::new(1.0, palette.glass_edge))
        .corner_radius(theme::GLASS_CORNER_RADIUS)
}

/// What shows through the glass at `rect`: the canvas, under the image's blurred copy
/// if it has one. The copy fades out past the image, letting the canvas show there.
/// The grid is left out: frosted glass would blur it away.
fn backdrop_shape(palette: &Palette, rect: Rect, backdrop: Option<PlacedBackdrop>) -> Shape {
    let radius = theme::GLASS_CORNER_RADIUS;
    let canvas = RectShape::filled(rect, radius, palette.canvas);
    let Some(backdrop) = backdrop else {
        return canvas.into();
    };
    let copy = RectShape::filled(rect, radius, Color32::WHITE)
        .with_texture(backdrop.texture, backdrop.uv(rect));
    Shape::Vec(vec![canvas.into(), copy.into()])
}
