//! The selected single images in the viewer while there are several: scattered like
//! prints thrown on a coffee table, over how many are selected.

use eframe::egui;
use egui::epaint::RectShape;
use egui::{Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, Sense, TextureHandle, Vec2};

use crate::image_pile::Pose;
use crate::opened_folder::OpenedFolder;
use crate::thumbnails::Thumbnail;
use crate::ui::fonts;
use crate::ui::theme;
use crate::ui::thumbnail_view;

/// Tallest a print gets, in points, so its image stays sharp in large windows.
const MAX_PRINT_HEIGHT: f32 = 320.0;
/// Print height as a share of the viewer's: a full pile is about 2.2 print heights
/// tall, and the caption goes under it.
const HEIGHT_SHARE: f32 = 0.38;
/// Print height as a share of the viewer's width: a full pile is about 3.3 print
/// heights wide.
const WIDTH_SHARE: f32 = 0.3;
/// How far the caption's top is below the middle of the pile, in print heights: clear
/// of the lowest corners.
const CAPTION_DISTANCE: f32 = 1.12;
/// How far the middle of the pile is above the viewer's, in print heights, so that pile
/// and caption together are centred.
const PILE_RAISE: f32 = 0.1;
/// How much larger a print looks at the top of its throw, as it is closer to the eye.
const LIFT_GROWTH: f32 = 0.25;
/// How much farther and softer the shadow of a print at the top of its throw falls, in
/// points.
const LIFT_SHADOW: f32 = 30.0;
/// Width of the white edge around each image, as on a print.
const PRINT_EDGE: f32 = 6.0;
/// Space between the caption and the hint under it.
const HINT_GAP: f32 = 6.0;
/// Size of the caption.
const CAPTION_SIZE: f32 = 20.0;

/// Texture coordinates that cover the whole texture.
const FULL_TEXTURE: Rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

/// Shows the selected single images of `folder` as a pile in the remaining space.
pub fn show(ui: &mut egui::Ui, folder: &OpenedFolder) {
    let (area, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
    let painter = ui.painter_at(area);
    let height = (area.height() * HEIGHT_SHARE)
        .min(area.width() * WIDTH_SHARE)
        .min(MAX_PRINT_HEIGHT);
    let center = area.center() - Vec2::new(0.0, height * PILE_RAISE);
    let slot_size = Vec2::new(height * theme::THUMBNAIL_ASPECT, height);

    let now = ui.input(|input| input.time);
    for print in folder.pile.prints() {
        let Some(pose) = print.pose(now) else {
            continue;
        };
        // The small thumbnail stands in until the print's own image is loaded.
        let image = ready(folder.pile_images.get(&print.path))
            .or_else(|| ready(folder.thumbnails.get(&print.path)));
        let size = slot_size * (1.0 + LIFT_GROWTH * pose.lift);
        let slot = Rect::from_center_size(center + pose.offset * height, size);
        paint_print(&painter, image, slot, pose);
    }
    if folder.pile.is_moving(now) {
        ui.ctx().request_repaint();
    }

    let caption_top = center + Vec2::new(0.0, height * CAPTION_DISTANCE);
    paint_caption(&painter, caption_top, folder.selected_singles.len());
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

/// Paints how many images are selected, centred under `top`, and how to delete them.
fn paint_caption(painter: &Painter, top: Pos2, count: usize) {
    let palette = theme::palette(painter.ctx());
    let caption = painter.text(
        top,
        Align2::CENTER_TOP,
        format!("{count} images selected"),
        FontId::new(CAPTION_SIZE, fonts::semibold()),
        palette.text_strong,
    );
    painter.text(
        caption.center_bottom() + Vec2::new(0.0, HINT_GAP),
        Align2::CENTER_TOP,
        "Press Delete to move them to the Trash",
        FontId::new(theme::BODY_SIZE, FontFamily::Proportional),
        palette.text_weak,
    );
}

/// The texture of `thumbnail`, once it is loaded.
fn ready(thumbnail: Option<&Thumbnail>) -> Option<&TextureHandle> {
    match thumbnail? {
        Thumbnail::Ready(texture) => Some(texture),
        Thumbnail::Loading | Thumbnail::Failed => None,
    }
}
