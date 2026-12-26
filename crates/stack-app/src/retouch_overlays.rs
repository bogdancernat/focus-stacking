//! What is drawn over the image while retouching: where the source frame is in focus,
//! and what is retouched already.

use eframe::egui;
use egui::{TextureHandle, TextureId, TextureOptions};
use stack_core::{ChangedCells, ImageSize, Orientation, PreviewImage};

use crate::brush_settings::BrushTool;
use crate::focus_areas;
use crate::loaded_result::LoadedResult;
use crate::thumbnails;

/// The outline around retouched parts, and the faint tint inside, as red, green, blue
/// and opacity: the same teal as the focus areas.
const OUTLINE: [u8; 4] = [0, 220, 235, 230];
const INSIDE: [u8; 4] = [0, 200, 215, 36];

/// Whether the viewer highlights where the source frame is in focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FocusHighlight {
    #[default]
    Off,
    On,
}

impl FocusHighlight {
    /// The other state.
    pub fn toggled(self) -> Self {
        match self {
            Self::Off => Self::On,
            Self::On => Self::Off,
        }
    }
}

/// The focus areas of one frame.
struct FocusAreas {
    /// The frame's position among the stacked ones.
    index: usize,
    texture: TextureHandle,
}

/// The overlays, each made when it is first needed.
#[derive(Default)]
pub struct RetouchOverlays {
    pub highlight: FocusHighlight,
    areas: Option<FocusAreas>,
    retouched: Option<TextureHandle>,
}

impl RetouchOverlays {
    /// Makes the overlays that are out of date: the focus areas of the frame at
    /// `picked` while they are highlighted, and what is retouched while erasing with `tool`. Call once per frame.
    pub fn follow(
        &mut self,
        loaded: &LoadedResult,
        picked: Option<usize>,
        tool: BrushTool,
        orientation: Orientation,
        egui_ctx: &egui::Context,
    ) {
        if self.highlight == FocusHighlight::On
            && let Some(index) = picked
            && self.areas.as_ref().is_none_or(|areas| areas.index != index)
        {
            self.areas =
                focus_areas::overlay(&loaded.depth, index, orientation).map(|overlay| FocusAreas {
                    index,
                    texture: thumbnails::upload(egui_ctx, "focus areas", &overlay),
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
    }

    /// Makes the overlay of what is retouched again, as that changed.
    pub fn forget_retouched(&mut self) {
        self.retouched = None;
    }

    /// The focus areas, while they are highlighted.
    pub fn areas(&self) -> Option<TextureId> {
        let areas = self.areas.as_ref()?;
        (self.highlight == FocusHighlight::On).then(|| areas.texture.id())
    }

    /// The outline of what is retouched, for erasing.
    pub fn retouched(&self) -> Option<TextureId> {
        Some(self.retouched.as_ref()?.id())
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
