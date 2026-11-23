//! Central area: a source frame, the live result while stacking, or the final result.
//!
//! In Frame mode, shows the selected file: its embedded JPEG, then its decoded RAW.
//! In Result mode, shows the selected stack's result. Scroll zooms, dragging pans.
//! In the grid layout, shows the shown folder's stacks side by side instead.
//!
//! The viewer only places the image. [`Glass`] paints it on the canvas behind the
//! panels, so a zoomed image can be panned under them.

use eframe::egui;
use egui::{Frame, Rect};
use egui_phosphor::regular as icons;

use crate::frame_preview::PreviewState;
use crate::opened_folder::OpenedFolder;
use crate::stack_result::ResultView;
use crate::thumbnails::Thumbnail;
use crate::tile_size::TileSize;
use crate::ui::glass::{Glass, PlacedImage};
use crate::ui::library::{Library, LibraryAction};
use crate::ui::look_toggle::{self, LookToggle};
use crate::ui::stack_grid;
use crate::ui::viewer_canvas::ViewerCanvas;
use crate::ui::viewer_toolbar;
use crate::ui::viewport::Viewport;
use crate::ui::widgets;
use crate::view_mode::{ViewChoice, ViewMode, ViewerLayout};
use crate::viewer_look::ViewerLook;

/// What the viewer did this frame.
pub struct ViewerResponse {
    /// The image to paint on the canvas, if one is shown.
    pub image: Option<PlacedImage>,
    /// The viewer's area between the panels, toolbar included.
    pub area: Rect,
    /// The look the user switched to with the toolbar's toggle.
    pub look: Option<ViewerLook>,
    /// The layout the user switched to, with the toolbar's button or its key.
    pub layout: Option<ViewerLayout>,
    /// The grid's tile size the user picked with the toolbar's slider.
    pub tile_size: Option<TileSize>,
    /// What the user asked for on a stack in the grid.
    pub grid_action: Option<LibraryAction>,
}

/// Shows the viewer as `choice` asks, falling back to Frame when the selected stack has
/// no `result`, and placing images by `viewport`. The grid shows the stacks of the
/// `library`'s folder. The toolbar names `gpu_name` on hover.
pub fn show(
    ui: &mut egui::Ui,
    glass: &mut Glass,
    library: &Library<'_>,
    choice: ViewChoice,
    result: Option<ResultView<'_>>,
    viewport: &mut Viewport,
    gpu_name: &str,
) -> ViewerResponse {
    // No fill: the canvas behind the panels shows through.
    egui::CentralPanel::default()
        .frame(Frame::new())
        .show(ui, |ui| {
            let area = ui.max_rect();
            let shown = choice.mode.shown_with(result);
            if choice.layout == ViewerLayout::Grid {
                let picks = viewer_toolbar::show(ui, glass, choice, shown, None, None, gpu_name);
                return ViewerResponse {
                    image: None,
                    area,
                    look: None,
                    layout: picks.layout,
                    tile_size: picks.tile_size,
                    grid_action: stack_grid::show(ui, library, choice.tile_size),
                };
            }
            let folder = library.folder;
            let raw_decode = folder.and_then(|folder| folder.preview.raw_decode());
            let toggle = look_toggle::support(shown, result, folder).map(|support| LookToggle {
                look: choice.look,
                support,
            });
            let picks = viewer_toolbar::show(
                ui,
                glass,
                choice,
                shown,
                raw_decode,
                toggle.as_ref(),
                gpu_name,
            );
            let mut canvas = ViewerCanvas {
                viewport,
                preset: picks.zoom,
                look: choice.look,
            };
            let image = match (shown, result, folder) {
                (ViewMode::Result, Some(result), _)
                | (ViewMode::Depth, Some(result @ ResultView::Loading), _) => {
                    stack_result(ui, result, &mut canvas)
                }
                (ViewMode::Depth, Some(ResultView::Final { depth, .. }), _) => {
                    Some(canvas.place(ui, &depth.texture))
                }
                (_, _, Some(folder)) => selected_file(ui, folder, &mut canvas),
                (_, _, None) => {
                    widgets::empty_state(
                        ui,
                        icons::IMAGES,
                        "Pick a folder of .ORF files to begin",
                        "Choose one in the library, drop one here, or press Cmd+O to add one",
                    );
                    None
                }
            };
            ViewerResponse {
                image,
                area,
                look: picks.look,
                layout: picks.layout,
                tile_size: None,
                grid_action: None,
            }
        })
        .inner
}

fn stack_result(
    ui: &mut egui::Ui,
    result: ResultView<'_>,
    canvas: &mut ViewerCanvas<'_>,
) -> Option<PlacedImage> {
    match result {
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

fn selected_file(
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
