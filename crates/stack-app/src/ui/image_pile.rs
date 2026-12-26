//! The selected stacks or single images in the viewer while there are several:
//! scattered like prints thrown on a coffee table, over how many are selected and
//! buttons that act on them all.

use std::path::Path;

use eframe::egui;
use egui::epaint::RectShape;
use egui::{
    Align, Align2, Button, Color32, FontId, Layout, Painter, Pos2, Rect, RichText, Sense,
    TextureHandle, UiBuilder, Vec2,
};
use egui_phosphor::regular as icons;

use crate::image_pile::Pose;
use crate::opened_folder::OpenedFolder;
use crate::thumbnails::Thumbnail;
use crate::ui::action_row::{self, Offer};
use crate::ui::fonts;
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::ui::widgets;

/// Tallest a print gets, in points, so its image stays sharp in large windows.
const MAX_PRINT_HEIGHT: f32 = 320.0;
/// Print height as a share of the space above the footer: a full pile is about
/// 2.2 print heights tall.
const HEIGHT_SHARE: f32 = 0.44;
/// Print height as a share of the viewer's width: a full pile is about 3.3 print
/// heights wide.
const WIDTH_SHARE: f32 = 0.3;
/// How far the caption's top is below the middle of the pile, in print heights: clear
/// of the lowest corners.
const CAPTION_DISTANCE: f32 = 1.12;
/// How much larger a print looks at the top of its throw, as it is closer to the eye.
const LIFT_GROWTH: f32 = 0.25;
/// How much farther and softer the shadow of a print at the top of its throw falls, in
/// points.
const LIFT_SHADOW: f32 = 30.0;
/// Width of the white edge around each image, as on a print.
const PRINT_EDGE: f32 = 6.0;
/// Height of the caption and the buttons under it.
const FOOTER_HEIGHT: f32 = 90.0;
/// Space between the caption and the buttons.
const CAPTION_GAP: f32 = 14.0;
/// Space between the buttons.
const BUTTON_GAP: f32 = 8.0;
/// Width of the Stack button: room for its longest label, "Restack Selected (100)",
/// and the shortcut.
const STACK_BUTTON_WIDTH: f32 = 230.0;
/// Width of the Move to Trash button.
const DELETE_BUTTON_WIDTH: f32 = 150.0;
/// Size of the caption.
const CAPTION_SIZE: f32 = 20.0;

/// Texture coordinates that cover the whole texture.
const FULL_TEXTURE: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

/// What the user asked for with the buttons under the pile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PileAction {
    /// Stack the selected stacks, as the button's offer says.
    Stack,
    /// Move the selected entries to the Trash, once the user confirms.
    Delete,
}

/// Shows the selected entries of `folder` as a pile in the remaining space, with a
/// button for `stack_offer`, if there is one, and one to delete them. Returns what the
/// user asked for.
pub fn show(
    ui: &mut egui::Ui,
    folder: &OpenedFolder,
    stack_offer: Option<&Offer>,
) -> Option<PileAction> {
    let (area, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    let painter = ui.painter_at(area);
    let height = ((area.height() - FOOTER_HEIGHT) * HEIGHT_SHARE)
        .min(area.width() * WIDTH_SHARE)
        .min(MAX_PRINT_HEIGHT);
    let center = area.center() - Vec2::new(0.0, FOOTER_HEIGHT / 2.0);
    let slot_size = Vec2::new(height * theme::THUMBNAIL_ASPECT, height);

    let now = ui.input(|input| input.time);
    for print in folder.pile.prints() {
        let Some(pose) = print.pose(now) else {
            continue;
        };
        let image = print_image(folder, &print.path);
        let size = slot_size * (1.0 + LIFT_GROWTH * pose.lift);
        let slot = Rect::from_center_size(center + pose.offset * height, size);
        paint_print(&painter, image, slot, pose);
    }
    if folder.pile.is_moving(now) {
        ui.ctx().request_repaint();
    }

    let caption_top = center + Vec2::new(0.0, height * CAPTION_DISTANCE);
    let stacks = folder.selected_stacks.len();
    let caption = if stacks > 0 {
        format!("{stacks} stacks selected")
    } else {
        format!("{} images selected", folder.selected_singles.len())
    };
    let caption = paint_caption(&painter, caption_top, caption);
    let buttons_top = caption.center_bottom() + Vec2::new(0.0, CAPTION_GAP);
    buttons(ui, buttons_top, stack_offer)
}

/// Paints one print fitted into `slot`, lying or flying as `pose` says. Without
/// an `image` yet, the print is blank.
fn paint_print(painter: &Painter, image: Option<&TextureHandle>, slot: Rect, pose: Pose) {
    let palette = theme::palette(painter.ctx());
    let image_rect = image.map_or(slot, |image| {
        thumbnail_view::fit_within(image.size_vec2(), slot)
    });
    let print = image_rect.expand(PRINT_EDGE);
    let radius = theme::ROW_CORNER_RADIUS;
    let turned = |shape: RectShape| shape.with_angle_and_pivot(pose.tilt, slot.center());

    let mut shadow = palette.glass_shadow;
    let lift = pose.lift * LIFT_SHADOW;
    shadow.offset[1] += lift as i8;
    shadow.blur += lift as u8;
    painter.add(turned(shadow.as_shape(print, radius)));
    painter.add(turned(RectShape::filled(print, radius, Color32::WHITE)));
    let picture = match image {
        Some(image) => RectShape::filled(image_rect, 0.0, Color32::WHITE)
            .with_texture(image.id(), FULL_TEXTURE),
        None => RectShape::filled(image_rect, 0.0, palette.canvas),
    };
    painter.add(turned(picture));
}

/// Paints `caption` centred under `top`. Returns where it went.
fn paint_caption(painter: &Painter, top: Pos2, caption: String) -> Rect {
    painter.text(
        top,
        Align2::CENTER_TOP,
        caption,
        FontId::new(CAPTION_SIZE, fonts::semibold()),
        theme::palette(painter.ctx()).text_strong,
    )
}

/// Shows the buttons side by side, centred under `top`. Returns the one clicked.
fn buttons(ui: &mut egui::Ui, top: Pos2, stack_offer: Option<&Offer>) -> Option<PileAction> {
    let width = match stack_offer {
        Some(_) => STACK_BUTTON_WIDTH + BUTTON_GAP + DELETE_BUTTON_WIDTH,
        None => DELETE_BUTTON_WIDTH,
    };
    let size = Vec2::new(width, theme::PRIMARY_BUTTON_HEIGHT);
    let rect = Rect::from_min_size(top - Vec2::new(width / 2.0, 0.0), size);
    let layout = Layout::left_to_right(Align::Center);
    // Not allocated in `ui`, since the pile has already taken the space.
    let mut row = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
    row.spacing_mut().item_spacing.x = BUTTON_GAP;
    let stack = stack_offer
        .and_then(|offer| action_row::lead_button(&mut row, offer, STACK_BUTTON_WIDTH))
        .map(|_| PileAction::Stack);
    let delete = delete_button(&mut row).then_some(PileAction::Delete);
    stack.or(delete)
}

/// The Move to Trash button. Returns whether it was clicked.
fn delete_button(ui: &mut egui::Ui) -> bool {
    let error = theme::palette(ui.ctx()).error;
    let label = RichText::new(widgets::MOVE_TO_TRASH).color(error);
    let button = Button::new((widgets::icon(icons::TRASH).color(error), label))
        .min_size(Vec2::new(DELETE_BUTTON_WIDTH, theme::PRIMARY_BUTTON_HEIGHT))
        .corner_radius(theme::ROW_CORNER_RADIUS);
    ui.add(button)
        .on_hover_text("Move the files of everything selected to the Trash (Delete)")
        .clicked()
}

/// The image on the print of `path`: the result of the stack it stands for, if that has
/// one, else the file itself. The small thumbnail stands in until the large one loads.
fn print_image<'a>(folder: &'a OpenedFolder, path: &Path) -> Option<&'a TextureHandle> {
    let result = folder.pile_stack_key(path).and_then(|key| {
        ready(folder.pile_results.get(key)).or_else(|| ready(folder.result_thumbnails.get(key)))
    });
    result
        .or_else(|| ready(folder.pile_images.get(path)))
        .or_else(|| ready(folder.thumbnails.get(path)))
}

/// The texture of `thumbnail`, once it is loaded.
fn ready(thumbnail: Option<&Thumbnail>) -> Option<&TextureHandle> {
    match thumbnail? {
        Thumbnail::Ready(texture) => Some(texture),
        Thumbnail::Loading | Thumbnail::Failed => None,
    }
}
