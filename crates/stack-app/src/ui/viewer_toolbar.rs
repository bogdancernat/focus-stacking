//! The viewer's toolbar: the grid switch, zoom buttons, whether the shown frame is its quick embedded
//! JPEG or its decoded RAW, the camera look toggle, the appearance menu, and a bug icon
//! with the app version and GPU on hover.
//!
//! The result and the depth map are picked in the filmstrip, after the frames.

use eframe::egui;
use egui::{Align, Key, Layout, Modifiers, Rect, RichText, Sense, Slider, UiBuilder, Vec2};
use egui_phosphor::regular as icons;

use crate::frame_preview::RawDecode;
use crate::tile_size::TileSize;
use crate::ui::about_icon;
use crate::ui::glass::Glass;
use crate::ui::look_toggle::{self, LookToggle};
use crate::ui::retouch_bar::RetouchAction;
use crate::ui::retouch_toggle::{self, RetouchToggle};
use crate::ui::segmented;
use crate::ui::theme;
use crate::ui::theme_menu;
use crate::ui::widgets::{self, ToggleState};
use crate::view_mode::{ViewChoice, ViewMode, ViewerLayout};
use crate::viewer_look::ViewerLook;

/// A zoom the toolbar sets in one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoomPreset {
    /// The whole image, as large as fits.
    Fit,
    /// 100%: one image pixel per screen pixel.
    ActualPixels,
}

/// Extra space between the bug icon and the toolbar's right end, on top of the
/// toolbar's margin: text and bare icons need more room than buttons to clear the
/// rounded corner.
const RIGHT_TEXT_PADDING: f32 = 10.0;

/// What the user picked in the toolbar, with a button or a shortcut.
pub struct ToolbarPicks {
    pub zoom: Option<ZoomPreset>,
    pub look: Option<ViewerLook>,
    pub layout: Option<ViewerLayout>,
    pub tile_size: Option<TileSize>,
    pub retouch: Option<RetouchAction>,
}

/// The image the toolbar's buttons act on. Empty in the grid.
#[derive(Clone, Copy, Default)]
pub struct ToolbarSubject<'a> {
    /// How far decoding the frame's RAW is.
    pub raw_decode: Option<&'a RawDecode>,
    /// The look toggle, when the image has a look to act on.
    pub look: Option<&'a LookToggle>,
    /// The Retouch button, when the image can be retouched.
    pub retouch: Option<RetouchToggle>,
}

/// Width of the grid's tile size slider, in points.
const TILE_SLIDER_WIDTH: f32 = 96.0;

/// Shows the toolbar for the viewer in `choice`'s layout and mode `shown`, with the
/// buttons `subject` has a use for. The zoom buttons show with an image, the tile size
/// slider with the grid.
pub fn show(
    ui: &mut egui::Ui,
    glass: &mut Glass,
    choice: ViewChoice,
    shown: ViewMode,
    subject: ToolbarSubject<'_>,
    gpu_name: &str,
) -> ToolbarPicks {
    let panel = egui::Panel::top("viewer_toolbar");
    glass.panel(ui, panel, theme::TOOLBAR_MARGIN, |ui| {
        // As tall as the segmented controls elsewhere, so the toolbar keeps its height.
        let size = Vec2::new(ui.available_width(), segmented::HEIGHT);
        let (row, _) = ui.allocate_exact_size(size, Sense::hover());
        let left = Layout::left_to_right(Align::Center);
        let (layout, zoom, tile_size) = in_row(ui, row, left, |ui| {
            let picked = layout_button(ui, choice.layout);
            match choice.layout {
                ViewerLayout::Image => (picked, zoom_buttons(ui), None),
                ViewerLayout::Grid => (picked, None, tile_size_slider(ui, choice.tile_size)),
            }
        });
        let right = Layout::right_to_left(Align::Center);
        let inset = row.with_max_x(row.right() - RIGHT_TEXT_PADDING);
        let (look, retouch) = in_row(ui, inset, right, |ui| {
            about_icon::show(ui, gpu_name);
            theme_menu::show(ui);
            let picked = subject.look.and_then(|look| look_toggle::show(ui, look));
            // The RAW status is about the frame, so it hides with the frame.
            if let (Some(raw_decode), ViewMode::Frame) = (subject.raw_decode, shown) {
                raw_status(ui, raw_decode);
            }
            let retouch = subject
                .retouch
                .and_then(|toggle| retouch_toggle::show(ui, toggle));
            (picked, retouch)
        });
        ToolbarPicks {
            zoom,
            look,
            layout,
            tile_size,
            retouch,
        }
    })
}

/// Lays out `add_contents` across `row`, which the toolbar has already taken.
fn in_row<R>(
    ui: &mut egui::Ui,
    row: Rect,
    layout: Layout,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let mut part = ui.new_child(UiBuilder::new().max_rect(row).layout(layout));
    add_contents(&mut part)
}

/// Laid out right to left, so the first widget added is the rightmost.
fn raw_status(ui: &mut egui::Ui, raw_decode: &RawDecode) {
    let palette = theme::palette(ui.ctx());
    let small =
        |glyph, text, color| widgets::icon_and_text_sized(glyph, text, color, theme::SMALL_SIZE);
    match raw_decode {
        // Scrubbing passes through these quickly, so stay quiet to avoid flicker.
        RawDecode::AwaitingEmbedded | RawDecode::Scheduled(_) => {}
        RawDecode::Running => {
            ui.label(
                RichText::new("Decoding RAW…")
                    .small()
                    .color(palette.text_weak),
            );
            ui.spinner();
        }
        RawDecode::Done => {
            ui.label(small(icons::APERTURE, "RAW", palette.text_weak))
                .on_hover_text("Showing the decoded RAW, not the camera's JPEG preview");
        }
        RawDecode::Failed(message) => {
            ui.label(small(icons::WARNING_CIRCLE, "RAW failed", palette.error))
                .on_hover_text(message);
        }
    }
}

/// The button that switches between the image and the grid, lit in the grid, and its
/// key. Returns the layout picked with either.
fn layout_button(ui: &mut egui::Ui, layout: ViewerLayout) -> Option<ViewerLayout> {
    let hint = match layout {
        ViewerLayout::Image => "Show the folder's stacks side by side (G)",
        ViewerLayout::Grid => "Back to the image (G)",
    };
    let state = match layout {
        ViewerLayout::Grid => ToggleState::On,
        ViewerLayout::Image => ToggleState::Off,
    };
    let button = widgets::toggle_button(ui, icons::SQUARES_FOUR, None, state);
    let clicked = ui.add(button).on_hover_text(hint).clicked();
    // While a stack is being renamed, G is typed into its name.
    let typing = ui.ctx().text_edit_focused();
    let pressed = !typing && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::G));
    (clicked || pressed).then(|| layout.toggled())
}

/// A slider for the grid's tile size, at `size`. Returns the size picked with it.
fn tile_size_slider(ui: &mut egui::Ui, size: TileSize) -> Option<TileSize> {
    ui.spacing_mut().slider_width = TILE_SLIDER_WIDTH;
    let mut width = size.width();
    let slider = Slider::new(&mut width, TileSize::RANGE).show_value(false);
    let changed = ui.add(slider).on_hover_text("Tile size").changed();
    changed.then(|| TileSize::new(width))
}

fn zoom_buttons(ui: &mut egui::Ui) -> Option<ZoomPreset> {
    let fit = ui
        .add(widgets::toolbar_button((
            widgets::icon(icons::CORNERS_OUT),
            "Fit",
        )))
        .on_hover_text("Fit the image to the window (F)");
    let actual = ui
        .add(widgets::toolbar_button("100%"))
        .on_hover_text("One image pixel per screen pixel (1)");
    // While a stack is being renamed, F and 1 are typed into its name.
    let typing = ui.ctx().text_edit_focused();
    let (fit_key, actual_key) = ui.input_mut(|input| {
        (
            !typing && input.consume_key(Modifiers::NONE, Key::F),
            !typing && input.consume_key(Modifiers::NONE, Key::Num1),
        )
    });
    if fit.clicked() || fit_key {
        Some(ZoomPreset::Fit)
    } else if actual.clicked() || actual_key {
        Some(ZoomPreset::ActualPixels)
    } else {
        None
    }
}
