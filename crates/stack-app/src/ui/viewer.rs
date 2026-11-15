//! Central area: a source frame, the live result while stacking, or the final result.
//!
//! In Frame mode, shows the selected file: its embedded JPEG, then its decoded RAW.
//! In Result mode, shows the selected stack's result. Scroll zooms, dragging pans.

use eframe::egui;
use egui::{Color32, CursorIcon, Frame, Pos2, Rect, Sense, TextureHandle};
use egui_phosphor::regular as icons;

use crate::frame_preview::PreviewState;
use crate::opened_folder::OpenedFolder;
use crate::stack_result::ResultView;
use crate::thumbnails::Thumbnail;
use crate::ui::theme;
use crate::ui::viewer_toolbar::{self, ToolbarAction, ZoomPreset};
use crate::ui::viewport::Viewport;
use crate::ui::widgets;
use crate::view_mode::ViewMode;

/// Scrolling zooms by e to the power of this per point: 100 points zoom about 1.65×.
const ZOOM_PER_SCROLL_POINT: f32 = 0.005;

/// Texture coordinates that cover the whole texture.
const FULL_TEXTURE: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

/// Where images are drawn, and a zoom preset picked this frame, still to apply.
struct Canvas<'a> {
    viewport: &'a mut Viewport,
    preset: Option<ZoomPreset>,
}

/// Shows the viewer in `mode`, falling back to Frame when the selected stack has no
/// `result`, and placing images by `viewport`. Returns a mode the user switched to.
pub fn show(
    ui: &mut egui::Ui,
    folder: Option<&OpenedFolder>,
    mode: ViewMode,
    result: Option<ResultView<'_>>,
    viewport: &mut Viewport,
) -> Option<ViewMode> {
    egui::CentralPanel::default()
        .frame(Frame::new().fill(theme::CANVAS))
        .show(ui, |ui| {
            let raw_decode = folder.and_then(|folder| folder.preview.raw_decode());
            let shown = mode.shown_with(result);
            let action = viewer_toolbar::show(ui, shown, result, raw_decode);
            let (picked, preset) = match action {
                Some(ToolbarAction::Show(mode)) => (Some(mode), None),
                Some(ToolbarAction::Zoom(preset)) => (None, Some(preset)),
                None => (None, None),
            };
            let mut canvas = Canvas { viewport, preset };
            match (picked.unwrap_or(shown), result, folder) {
                (ViewMode::Result, Some(result), _) => stack_result(ui, result, &mut canvas),
                (ViewMode::Depth, Some(ResultView::Final { depth, .. }), _) => {
                    canvas.draw(ui, depth);
                }
                (_, _, Some(folder)) => selected_file(ui, folder, &mut canvas),
                (_, _, None) => widgets::empty_state(
                    ui,
                    icons::IMAGES,
                    "Open a folder of .ORF files to begin",
                    "Press Cmd+O, or use Open Folder in the library",
                ),
            }
            picked
        })
        .inner
}

fn stack_result(ui: &mut egui::Ui, result: ResultView<'_>, canvas: &mut Canvas<'_>) {
    match result {
        ResultView::Live(Some(texture)) | ResultView::Final { image: texture, .. } => {
            canvas.draw(ui, texture);
        }
        ResultView::Live(None) => widgets::empty_state(
            ui,
            icons::STACK,
            "Stacking…",
            "The result builds up here after the first frames",
        ),
    }
}

fn selected_file(ui: &mut egui::Ui, folder: &OpenedFolder, canvas: &mut Canvas<'_>) {
    let Some((path, state)) = folder.preview.shown() else {
        widgets::empty_state(
            ui,
            icons::IMAGES,
            "Nothing selected",
            "Select a stack or a single image in the library",
        );
        return;
    };
    match state {
        PreviewState::Ready(texture) => canvas.draw(ui, texture),
        // The thumbnail stands in until the full preview is decoded, so scrubbing feels instant.
        PreviewState::Loading => {
            if let Some(Thumbnail::Ready(texture)) = folder.thumbnails.get(path) {
                canvas.draw(ui, texture);
            }
        }
        PreviewState::Failed(message) => {
            widgets::empty_state(ui, icons::WARNING_CIRCLE, "Cannot show this file", message);
        }
    }
}

impl Canvas<'_> {
    /// Draws `texture` in the remaining space, zooming on scroll or pinch and panning
    /// on drag.
    fn draw(&mut self, ui: &mut egui::Ui, texture: &TextureHandle) {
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
        ui.painter_at(area)
            .image(texture.id(), rect, FULL_TEXTURE, Color32::WHITE);
    }
}
