//! The image the viewer places: a stack's result or a file's preview, or a message in
//! its place while there is none.

use eframe::egui;
use egui_phosphor::regular as icons;

use crate::frame_preview::PreviewState;
use crate::opened_folder::OpenedFolder;
use crate::retouch_session::{Peek, RetouchView};
use crate::stack_result::ResultView;
use crate::thumbnails::Thumbnail;
use crate::ui::glass::PlacedImage;
use crate::ui::viewer_canvas::ViewerCanvas;
use crate::ui::widgets;

/// Places `result`, or the frame it is retouched from while that is peeked at.
pub fn stack_result(
    ui: &mut egui::Ui,
    result: ResultView<'_>,
    canvas: &mut ViewerCanvas<'_>,
) -> Option<PlacedImage> {
    match result {
        // The source frame lies exactly where the result does.
        ResultView::Final {
            retouch:
                Some(RetouchView {
                    source: Some(source),
                    peek: Peek::Source,
                    ..
                }),
            ..
        } => Some(canvas.place(ui, source)),
        ResultView::Live(Some(image)) | ResultView::Final { image, .. } => {
            Some(canvas.place(ui, &image.texture))
        }
        ResultView::Live(None) => {
            widgets::empty_state(
                ui,
                icons::STACK,
                "Stacking…",
                "The result builds up here after the first frames",
            );
            None
        }
        ResultView::Loading => {
            widgets::empty_state(
                ui,
                icons::STACK,
                "Loading the result…",
                "Reading it back from the result cache",
            );
            None
        }
    }
}

/// Places the file shown in `folder`: its preview, or its thumbnail until that is ready.
pub fn selected_file(
    ui: &mut egui::Ui,
    folder: &OpenedFolder,
    canvas: &mut ViewerCanvas<'_>,
) -> Option<PlacedImage> {
    let Some((path, state)) = folder.preview.shown() else {
        widgets::empty_state(
            ui,
            icons::IMAGES,
            "Nothing selected",
            "Select a stack or a single image in the library",
        );
        return None;
    };
    match state {
        PreviewState::Ready(texture) => Some(canvas.place(ui, texture)),
        // The thumbnail stands in until the full preview is decoded, so scrubbing feels instant.
        PreviewState::Loading => match folder.thumbnails.get(path) {
            Some(Thumbnail::Ready(thumbnail)) => Some(canvas.place_texture(ui, thumbnail, None)),
            _ => None,
        },
        PreviewState::Failed(message) => {
            widgets::empty_state(ui, icons::WARNING_CIRCLE, "Cannot show this file", message);
            None
        }
    }
}
