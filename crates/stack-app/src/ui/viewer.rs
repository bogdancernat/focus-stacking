//! Central area: a source frame, the live result while stacking, or the final result.
//!
//! In Frame mode, shows the selected file: its embedded JPEG, then its decoded RAW.
//! In Result mode, shows the selected stack's result. Scroll zooms, dragging pans.
//! Several selected stacks or single images are scattered like prints on a table.
//! In the grid layout, shows the shown folder's stacks side by side instead.
//!
//! The viewer only places the image. [`Glass`] paints it on the canvas behind the
//! panels, so a zoomed image can be panned under them.

use eframe::egui;
use egui::{Frame, Rect};
use egui_phosphor::regular as icons;

use crate::brush_settings::BrushTool;
use crate::result_view::ResultView;
use crate::retouch_view::{Peek, RetouchView};
use crate::tile_size::TileSize;
use crate::ui::brush_canvas::{BrushState, CanvasGesture};
use crate::ui::glass::{Glass, PlacedImage};
use crate::ui::image_pile::{self, PileAction};
use crate::ui::library::{Library, LibraryAction};
use crate::ui::look_toggle::{self, LookToggle};
use crate::ui::retouch_bar::{self, RetouchAction};
use crate::ui::retouch_toggle::RetouchToggle;
use crate::ui::stack_grid;
use crate::ui::viewer_canvas::{CanvasTool, ViewerCanvas};
use crate::ui::viewer_image;
use crate::ui::viewer_toolbar::{self, ToolbarSubject};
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
    /// What the user did on the image while retouching.
    pub gesture: Option<CanvasGesture>,
    /// What the user asked for with the Retouch button or in its bar.
    pub retouch: Option<RetouchAction>,
    /// What the user asked for under the pile of selected entries.
    pub pile: Option<PileAction>,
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
                let picks = viewer_toolbar::show(
                    ui,
                    glass,
                    choice,
                    shown,
                    ToolbarSubject::default(),
                    gpu_name,
                );
                return ViewerResponse {
                    image: None,
                    area,
                    look: None,
                    layout: picks.layout,
                    tile_size: picks.tile_size,
                    gesture: None,
                    retouch: None,
                    pile: None,
                    grid_action: stack_grid::show(ui, library, choice.tile_size),
                };
            }
            let folder = library.folder;
            let pile = folder.filter(|folder| folder.shows_pile());
            // A pile shows no single file or result that the toolbar could tell about.
            let result = result.filter(|_| pile.is_none());
            let shown = choice.mode.shown_with(result);
            let shown_file = folder.filter(|_| pile.is_none());
            let raw_decode = shown_file.and_then(|folder| folder.preview.raw_decode());
            let toggle =
                look_toggle::support(shown, result, shown_file).map(|support| LookToggle {
                    look: choice.look,
                    support,
                });
            let picks = viewer_toolbar::show(
                ui,
                glass,
                choice,
                shown,
                ToolbarSubject {
                    raw_decode,
                    look: toggle.as_ref(),
                    retouch: RetouchToggle::of(shown, result),
                },
                gpu_name,
            );
            let retouch = match result {
                Some(ResultView::Final { retouch, .. }) => retouch,
                _ => None,
            };
            let bar_action = retouch.and_then(|retouch| retouch_bar::show(ui, glass, &retouch));
            let mut canvas = ViewerCanvas {
                viewport,
                preset: picks.zoom,
                look: choice.look,
                tool: retouch.map_or(CanvasTool::Pan, |retouch| {
                    canvas_tool(&retouch, choice.look)
                }),
                overlays: retouch.map_or([None; 2], |retouch| [retouch.areas, retouch.retouched]),
                gesture: None,
            };
            let mut pile_action = None;
            let image = match (shown, result, folder) {
                (_, _, Some(folder)) if pile.is_some() => {
                    pile_action = image_pile::show(ui, folder, library.pile_offer.as_ref());
                    None
                }
                (ViewMode::Result, Some(result), _)
                | (ViewMode::Depth, Some(result @ ResultView::Loading), _) => {
                    viewer_image::stack_result(ui, result, &mut canvas)
                }
                (ViewMode::Depth, Some(ResultView::Final { depth, .. }), _) => {
                    Some(canvas.place(ui, &depth.texture))
                }
                (_, _, Some(folder)) => viewer_image::selected_file(ui, folder, &mut canvas),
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
                gesture: canvas.gesture,
                retouch: picks.retouch.or(bar_action),
                pile: pile_action,
                grid_action: None,
            }
        })
        .inner
}

/// What dragging on the image does while retouching, with images shown in `look`.
fn canvas_tool(retouch: &RetouchView<'_>, look: ViewerLook) -> CanvasTool {
    // The frame itself is shown, not what painting would change.
    if retouch.peek == Peek::Source {
        return CanvasTool::Pan;
    }
    let (ready, preview) = match retouch.settings.tool {
        BrushTool::Paint => {
            let texture = retouch.source.map(|source| source.shown(look).image.id());
            (texture.is_some(), texture)
        }
        BrushTool::Erase => (retouch.source_number.is_some(), None),
    };
    let state = if ready {
        BrushState::Ready
    } else {
        BrushState::Waiting
    };
    CanvasTool::Brush(retouch.settings, state, preview)
}
