//! Central area: a source frame, the live result while stacking, or the final result.
//!
//! Shows the live result while a stack runs, otherwise the selected file fitted to
//! the window: its embedded JPEG, then its decoded RAW.

use eframe::egui;
use egui::{Frame, Sense, TextureHandle};
use egui_phosphor::regular as icons;

use crate::frame_preview::PreviewState;
use crate::opened_folder::OpenedFolder;
use crate::thumbnails::Thumbnail;
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::ui::viewer_toolbar;
use crate::ui::widgets;

pub fn show(ui: &mut egui::Ui, folder: Option<&OpenedFolder>, live_result: Option<&TextureHandle>) {
    egui::CentralPanel::default()
        .frame(Frame::new().fill(theme::CANVAS))
        .show(ui, |ui| {
            let raw_decode = folder.and_then(|folder| folder.preview.raw_decode());
            viewer_toolbar::show(ui, raw_decode);
            if let Some(texture) = live_result {
                fitted_image(ui, texture);
                return;
            }
            match folder {
                Some(folder) => selected_file(ui, folder),
                None => widgets::empty_state(
                    ui,
                    icons::IMAGES,
                    "Open a folder of .ORF files to begin",
                    "Press Cmd+O, or use Open Folder in the library",
                ),
            }
        });
}

fn selected_file(ui: &mut egui::Ui, folder: &OpenedFolder) {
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
        PreviewState::Ready(texture) => fitted_image(ui, texture),
        // The thumbnail stands in until the full preview is decoded, so scrubbing feels instant.
        PreviewState::Loading => {
            if let Some(Thumbnail::Ready(texture)) = folder.thumbnails.get(path) {
                fitted_image(ui, texture);
            }
        }
        PreviewState::Failed(message) => {
            widgets::empty_state(ui, icons::WARNING_CIRCLE, "Cannot show this file", message);
        }
    }
}

/// Draws `texture` as large as fits in the remaining space, inside a margin.
fn fitted_image(ui: &mut egui::Ui, texture: &TextureHandle) {
    let (area, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    let slot = area.shrink(f32::from(theme::PANEL_PADDING));
    thumbnail_view::paint_fitted(&ui.painter_at(area), texture, slot);
}
