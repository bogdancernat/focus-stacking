//! Central area: a source frame, the live result while stacking, or the final result.
//!
//! In Frame mode, shows the selected file fitted to the window: its embedded JPEG,
//! then its decoded RAW. In Result mode, shows the selected stack's result.

use eframe::egui;
use egui::{Frame, Sense, TextureHandle};
use egui_phosphor::regular as icons;

use crate::frame_preview::PreviewState;
use crate::opened_folder::OpenedFolder;
use crate::stack_result::ResultView;
use crate::thumbnails::Thumbnail;
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::ui::viewer_toolbar;
use crate::ui::widgets;
use crate::view_mode::ViewMode;

/// Shows the viewer in `mode`, falling back to Frame when the selected stack has no
/// `result`. Returns a mode the user switched to.
pub fn show(
    ui: &mut egui::Ui,
    folder: Option<&OpenedFolder>,
    mode: ViewMode,
    result: Option<ResultView<'_>>,
) -> Option<ViewMode> {
    egui::CentralPanel::default()
        .frame(Frame::new().fill(theme::CANVAS))
        .show(ui, |ui| {
            let raw_decode = folder.and_then(|folder| folder.preview.raw_decode());
            let shown = if result.is_some() {
                mode
            } else {
                ViewMode::Frame
            };
            let picked = viewer_toolbar::show(ui, shown, result.is_some(), raw_decode);
            match (picked.unwrap_or(shown), result, folder) {
                (ViewMode::Result, Some(result), _) => stack_result(ui, result),
                (_, _, Some(folder)) => selected_file(ui, folder),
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

fn stack_result(ui: &mut egui::Ui, result: ResultView<'_>) {
    match result {
        ResultView::Live(Some(texture)) | ResultView::Final(texture) => fitted_image(ui, texture),
        ResultView::Live(None) => widgets::empty_state(
            ui,
            icons::STACK,
            "Stacking…",
            "The result builds up here after the first frames",
        ),
    }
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
