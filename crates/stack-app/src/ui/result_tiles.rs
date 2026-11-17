//! The filmstrip's tiles after the frames: an accent arrow, then the stack's result and
//! its depth map. Clicking one shows it in the viewer.

use eframe::egui;
use egui::{Align2, FontId, Id, Pos2, Rect, Sense, Spinner, TextureHandle, Vec2};
use egui_phosphor::regular as icons;
use stack_core::FocusStack;

use crate::stack_result::ResultView;
use crate::ui::filmstrip::FilmstripAction;
use crate::ui::fonts;
use crate::ui::frame_thumbnail;
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::view_mode::ViewMode;

/// Space on each side of the arrow between the frames and the result, in points.
const ARROW_MARGIN: f32 = 10.0;

/// Diameter of the spinner over the result while it is being stacked, in points.
const SPINNER_SIZE: f32 = theme::OVERLAY_ICON_SIZE;

/// Room between the spinner and the edge of the dark disc behind it, in points.
const SPINNER_PADDING: f32 = 6.0;

/// What a tile draws.
#[derive(Clone, Copy)]
enum TileImage<'a> {
    /// The image's thumbnail.
    Ready(&'a TextureHandle),
    /// Nothing yet: the result is loading, or stacking hasn't produced a live result.
    Pending,
}

/// Whether the filmstrip scrolls to the result and depth tiles this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileScroll {
    /// The viewer just switched to the result or the depth map: bring their tiles into view.
    ToTiles,
    /// Leave the strip where the user scrolled it.
    Keep,
}

impl TileScroll {
    /// Scrolls to the tiles when the viewer's mode `shown` has just changed to the
    /// result or the depth map, as when stacking starts or on <kbd>Space</kbd>, or when
    /// `stack` was just shown in one of them. Call every frame the filmstrip shows a
    /// stack, so it sees each change.
    pub fn on_switch(ui: &egui::Ui, stack: &FocusStack, shown: ViewMode) -> Self {
        let id = ui.scope_id().with("shown stack and view mode");
        // Known by its first frame, which stays the same when other stacks are deleted.
        let stack_id = id.with(stack.frames.first().map(|frame| &frame.path));
        let current = (stack_id, shown);
        let previous = ui.data_mut(|data| {
            let previous = data.get_temp::<(Id, ViewMode)>(id);
            data.insert_temp(id, current);
            previous
        });
        match shown {
            ViewMode::Frame => Self::Keep,
            ViewMode::Result | ViewMode::Depth if previous == Some(current) => Self::Keep,
            ViewMode::Result | ViewMode::Depth => Self::ToTiles,
        }
    }
}

/// Draws the arrow and the tiles `result` offers, each in a `size` slot like a frame's,
/// outlining the one the viewer shows in mode `shown`, and scrolls to them as `scroll`
/// asks. Returns the tile clicked.
pub fn show(
    ui: &mut egui::Ui,
    result: ResultView<'_>,
    shown: ViewMode,
    size: Vec2,
    scroll: TileScroll,
) -> Option<FilmstripAction> {
    arrow(ui, size.y);
    let mut picked = None;
    let result_hint = match result {
        ResultView::Live(_) => "The result so far, building up while stacking (Space)",
        ResultView::Loading | ResultView::Final { .. } => "The stacked result (Space)",
    };
    let result_tile = tile(
        ui,
        size,
        result_image(result),
        "Result",
        shown == ViewMode::Result,
    );
    if let ResultView::Live(_) = result {
        paint_spinner(ui, frame_thumbnail::image_rect(result_tile.rect));
    }
    if result_tile.on_hover_text(result_hint).clicked() {
        picked = Some(FilmstripAction::ShowResult);
    }
    if let Some(depth) = depth_image(result) {
        let depth_tile = tile(ui, size, depth, "Depth", shown == ViewMode::Depth);
        let depth_hint = "Which frame is sharpest where, nearest white (D)";
        if depth_tile.on_hover_text(depth_hint).clicked() {
            picked = Some(FilmstripAction::ShowDepth);
        }
    }
    // The tiles end the strip, so its end brings them into view.
    if scroll == TileScroll::ToTiles {
        ui.scroll_to_cursor(None);
    }
    picked
}

fn result_image(result: ResultView<'_>) -> TileImage<'_> {
    match result {
        ResultView::Live(Some(image)) | ResultView::Final { image, .. } => {
            TileImage::Ready(&image.thumbnail)
        }
        ResultView::Live(None) | ResultView::Loading => TileImage::Pending,
    }
}

/// The depth map's tile, once stacking has finished.
fn depth_image(result: ResultView<'_>) -> Option<TileImage<'_>> {
    match result {
        ResultView::Live(_) => None,
        ResultView::Loading => Some(TileImage::Pending),
        ResultView::Final { depth, .. } => Some(TileImage::Ready(&depth.thumbnail)),
    }
}

/// An accent arrow, centered on the thumbnails of slots `slot_height` points high.
fn arrow(ui: &mut egui::Ui, slot_height: f32) {
    ui.add_space(ARROW_MARGIN);
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(theme::ICON_SIZE, slot_height), Sense::hover());
    let center_y = rect.top() + frame_thumbnail::thumbnail_height(slot_height) / 2.0;
    let accent = theme::palette(ui.ctx()).accent;
    ui.painter().text(
        Pos2::new(rect.center().x, center_y),
        Align2::CENTER_CENTER,
        icons::ARROW_RIGHT,
        FontId::new(theme::ICON_SIZE, fonts::icons()),
        accent,
    );
    ui.add_space(ARROW_MARGIN);
}

/// Allocates a clickable `size` slot and draws `image` in it, tagged with `label`.
fn tile(
    ui: &mut egui::Ui,
    size: Vec2,
    image: TileImage<'_>,
    label: &str,
    outlined: bool,
) -> egui::Response {
    // Not focusable, like the frames: a focused widget would also move on ← / →.
    let (slot, response) = ui.allocate_exact_size(size, Sense::CLICK);
    let image_rect = frame_thumbnail::image_rect(slot);
    let painter = ui.painter_at(image_rect);
    let canvas = theme::palette(ui.ctx()).canvas;
    painter.rect_filled(image_rect, theme::THUMBNAIL_CORNER_RADIUS, canvas);
    if let TileImage::Ready(texture) = image {
        thumbnail_view::paint_fitted(&painter, texture, image_rect);
    }
    thumbnail_view::paint_tag(&painter, image_rect, label, theme::OVERLAY_TEXT);
    if outlined {
        thumbnail_view::outline(ui, image_rect);
    }
    response
}

/// A spinner on a dark disc in the middle of `image`, readable over any photo.
fn paint_spinner(ui: &egui::Ui, image: Rect) {
    let center = image.center();
    let disc_radius = SPINNER_SIZE / 2.0 + SPINNER_PADDING;
    ui.painter()
        .circle_filled(center, disc_radius, theme::TAG_BACKGROUND);
    let spinner_rect = Rect::from_center_size(center, Vec2::splat(SPINNER_SIZE));
    Spinner::new()
        .size(SPINNER_SIZE)
        .color(theme::OVERLAY_TEXT)
        .paint_at(ui, spinner_rect);
}
