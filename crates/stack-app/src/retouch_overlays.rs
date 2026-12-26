//! What is drawn over the image while retouching: where the source frame is in focus,
//! and what is retouched already.

use std::time::{Duration, Instant};

use eframe::egui;
use egui::{TextureHandle, TextureId, TextureOptions};
use stack_core::{ChangedCells, ImageSize, Orientation, PreviewImage};

use crate::brush_settings::BrushTool;
use crate::focus_areas;
use crate::loaded_result::LoadedResult;
use crate::thumbnails;

/// How long the focus areas show after another frame is picked, before they fade.
const AREAS_SHOWN_FOR: Duration = Duration::from_millis(1400);

/// How long they take to fade.
const AREAS_FADE: Duration = Duration::from_millis(400);

/// The outline around retouched parts, and the faint tint inside, as red, green, blue
/// and opacity: the same teal as the focus areas.
const OUTLINE: [u8; 4] = [0, 220, 235, 230];
const INSIDE: [u8; 4] = [0, 200, 215, 36];

/// Whether the focus areas are asked for, rather than shown briefly on their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AreasRequest {
    #[default]
    None,
    /// Their key is held.
    Held,
}

/// An image drawn over all of the viewer's image.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Overlay {
    pub texture: TextureId,
    /// From 0, invisible, to 1.
    pub opacity: f32,
}

/// The focus areas of one frame.
struct FocusAreas {
    /// The frame's position among the stacked ones.
    index: usize,
    texture: TextureHandle,
    /// When the frame was picked.
    since: Instant,
}

/// The overlays, each made when it is first needed.
#[derive(Default)]
pub struct RetouchOverlays {
    pub request: AreasRequest,
    areas: Option<FocusAreas>,
    retouched: Option<TextureHandle>,
}

impl RetouchOverlays {
    /// Makes the overlays that are out of date: the focus areas of the frame at
    /// `picked`, and what is retouched while erasing with `tool`. Call once per frame.
    pub fn follow(
        &mut self,
        loaded: &LoadedResult,
        picked: Option<usize>,
        tool: BrushTool,
        orientation: Orientation,
        egui_ctx: &egui::Context,
    ) {
        if let Some(index) = picked
            && self.areas.as_ref().is_none_or(|areas| areas.index != index)
        {
            self.areas =
                focus_areas::overlay(&loaded.depth, index, orientation).map(|overlay| FocusAreas {
                    index,
                    texture: thumbnails::upload(egui_ctx, "focus areas", &overlay),
                    since: Instant::now(),
                });
        }
        if tool == BrushTool::Erase && self.retouched.is_none() {
            self.retouched =
                retouched_overlay(&loaded.canvas.changed_cells(), orientation).map(|overlay| {
                    let image = thumbnails::color_image(&overlay);
                    // Crisp cells keep the outline a line.
                    egui_ctx.load_texture("retouched areas", image, TextureOptions::NEAREST)
                });
        }
        self.keep_fading(egui_ctx);
    }

    /// Makes the overlay of what is retouched again, as that changed.
    pub fn forget_retouched(&mut self) {
        self.retouched = None;
    }

    /// The focus areas, while they are asked for or a frame was just picked.
    pub fn areas(&self) -> Option<Overlay> {
        let areas = self.areas.as_ref()?;
        let opacity = match self.request {
            AreasRequest::Held => 1.0,
            AreasRequest::None => {
                let fading = areas.since.elapsed().saturating_sub(AREAS_SHOWN_FOR);
                1.0 - fading.div_duration_f32(AREAS_FADE)
            }
        };
        (opacity > 0.0).then(|| Overlay {
            texture: areas.texture.id(),
            opacity,
        })
    }

    /// The outline of what is retouched, for erasing.
    pub fn retouched(&self) -> Option<Overlay> {
        let texture = self.retouched.as_ref()?.id();
        Some(Overlay {
            texture,
            opacity: 1.0,
        })
    }

    /// Repaints when the focus areas start to fade, and while they do.
    fn keep_fading(&self, egui_ctx: &egui::Context) {
        let Some(areas) = &self.areas else {
            return;
        };
        let shown = areas.since.elapsed();
        if shown < AREAS_SHOWN_FOR {
            egui_ctx.request_repaint_after(AREAS_SHOWN_FOR - shown);
        } else if shown < AREAS_SHOWN_FOR + AREAS_FADE {
            egui_ctx.request_repaint();
        }
    }
}

/// `cells` outlined, turned upright by `orientation`.
fn retouched_overlay(cells: &ChangedCells, orientation: Orientation) -> Option<PreviewImage> {
    let ImageSize { width, height } = cells.size;
    let columns = width as usize;
    let changed = |x: i64, y: i64| {
        let inside = (0..i64::from(width)).contains(&x) && (0..i64::from(height)).contains(&y);
        inside && cells.changed[y as usize * columns + x as usize]
    };
    let mut texels = Vec::with_capacity(cells.changed.len() * PreviewImage::CHANNELS);
    for y in 0..i64::from(height) {
        for x in 0..i64::from(width) {
            let texel = if !changed(x, y) {
                [0; 4]
            } else if changed(x - 1, y)
                && changed(x + 1, y)
                && changed(x, y - 1)
                && changed(x, y + 1)
            {
                INSIDE
            } else {
                OUTLINE
            };
            texels.extend_from_slice(&texel);
        }
    }
    let overlay = PreviewImage::from_pixels(cells.size, texels).ok()?;
    Some(overlay.upright(orientation))
}
