//! One clickable library entry: a thumbnail or an icon, a title over a subtitle, and
//! badges on the right, on a highlight that reaches a little into the panel's padding.

use eframe::egui;
use egui::{
    Align, Align2, Color32, FontFamily, FontId, Layout, Pos2, Rect, Sense, UiBuilder, Vec2,
};

use crate::thumbnails::Thumbnail;
use crate::ui::fonts;
use crate::ui::theme::{self, Palette};
use crate::ui::thumbnail_view;
use crate::ui::two_line_text::TwoLineText;

/// Size of an entry's thumbnail: the 4:3 of the sensor, big enough to tell stacks apart.
const THUMBNAIL_SIZE: Vec2 = Vec2::new(56.0, 42.0);
/// Space above and below the thumbnail, inside the highlight.
const PADDING_Y: f32 = 5.0;
/// How far the highlight reaches past the entry's contents on the left and right.
/// The contents then line up with the panel's other contents, and the highlight
/// still leaves them room.
const BLEED: f32 = 6.0;
/// Height of an entry with an icon instead of a thumbnail: room for its two lines.
pub const ICON_ROW_HEIGHT: f32 = 38.0;
/// Size of an entry's icon: a little bigger than the icons in text, as it stands
/// beside two lines.
const ICON_SIZE: f32 = 20.0;
/// Space between the thumbnail or icon and the text.
const LEADING_GAP: f32 = 10.0;
/// Space between the text and the badges.
const BADGE_GAP: f32 = 6.0;
/// Space between neighbouring entries, so their highlights don't touch.
pub const ROW_GAP: f32 = 2.0;

/// How a library entry is selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowSelection {
    /// The entry the viewer shows.
    Shown,
    /// Selected along with the shown entry, so actions act on both.
    Selected,
    NotSelected,
}

/// What an entry shows at its left end.
#[derive(Clone, Copy)]
pub enum Leading<'a> {
    /// A thumbnail, or its placeholder while it loads.
    Thumbnail(Option<&'a Thumbnail>),
    /// A Phosphor icon in a color, for an entry without an image, such as a folder.
    Icon(&'a str, Color32),
}

/// What the user did to an entry, and where its thumbnail or icon went.
pub struct RowResponse {
    /// Clicks on the entry. It also answers right-clicks, so callers can attach a
    /// context menu to it.
    pub response: egui::Response,
    /// Where the thumbnail or icon is drawn, for marks painted over it.
    pub leading: Rect,
    /// The title's line, for a field to rename the entry in place.
    pub title: Rect,
}

/// Shows an entry the full width of `ui`, with `add_badges` laid out right to left
/// at its right end.
pub fn show(
    ui: &mut egui::Ui,
    selection: RowSelection,
    leading: Leading<'_>,
    text: &TwoLineText<'_>,
    add_badges: impl FnOnce(&mut egui::Ui),
) -> RowResponse {
    let height = match leading {
        Leading::Thumbnail(_) => THUMBNAIL_SIZE.y + 2.0 * PADDING_Y,
        Leading::Icon(..) => ICON_ROW_HEIGHT,
    };
    let size = Vec2::new(ui.available_width(), height);
    // Not focusable, so ← / → keep stepping through frames after an entry is clicked.
    let (rect, response) = ui.allocate_exact_size(size, Sense::CLICK);

    let palette = theme::palette(ui.ctx());
    let highlight = rect.expand2(Vec2::new(BLEED, 0.0));
    let fill = highlight_fill(palette, selection, &response);
    ui.painter()
        .rect_filled(highlight, theme::ROW_CORNER_RADIUS, fill);

    let leading_rect = paint_leading(ui, rect, leading);
    let text_left = leading_rect.right() + LEADING_GAP;
    let badges = badges_rect(ui, rect, text_left, add_badges);
    let text_right = badges.map_or(rect.right(), |badges| badges.left() - BADGE_GAP);
    let text_rect = Rect::from_x_y_ranges(text_left..=text_right, rect.y_range());
    let title_font = FontId::new(theme::BODY_SIZE, FontFamily::Proportional);
    let title = text.paint(ui, text_rect, title_font, title_color(palette, selection));

    RowResponse {
        response,
        leading: leading_rect,
        title,
    }
}

/// Paints `leading` at the left end of `row`. Returns where it went.
fn paint_leading(ui: &egui::Ui, row: Rect, leading: Leading<'_>) -> Rect {
    match leading {
        Leading::Thumbnail(thumbnail) => {
            let slot = Align2::LEFT_CENTER.align_size_within_rect(THUMBNAIL_SIZE, row);
            thumbnail_view::paint(&ui.painter_at(slot), thumbnail, slot);
            slot
        }
        Leading::Icon(glyph, color) => {
            let slot_size = Vec2::splat(ICON_SIZE);
            let slot = Align2::LEFT_CENTER.align_size_within_rect(slot_size, row);
            let font = FontId::new(ICON_SIZE, fonts::icons());
            ui.painter()
                .text(slot.center(), Align2::CENTER_CENTER, glyph, font, color);
            slot
        }
    }
}

/// The highlight behind an entry: the accent for selected entries, a faint wash for
/// the entry under the pointer.
pub fn highlight_fill(
    palette: &Palette,
    selection: RowSelection,
    response: &egui::Response,
) -> Color32 {
    // An open context menu keeps its entry lit, so it is clear which entry it acts on.
    let is_lit = response.hovered() || response.context_menu_opened();
    match selection {
        RowSelection::Shown => palette.selection_fill,
        RowSelection::Selected => palette.selection_fill_weak,
        RowSelection::NotSelected if is_lit => palette.row_hover_fill,
        RowSelection::NotSelected => Color32::TRANSPARENT,
    }
}

/// Lays out the badges from the right end of `row`. Returns the space they take,
/// or `None` if there are none.
fn badges_rect(
    ui: &mut egui::Ui,
    row: Rect,
    text_left: f32,
    add_badges: impl FnOnce(&mut egui::Ui),
) -> Option<Rect> {
    let area = Rect::from_min_max(Pos2::new(text_left, row.top()), row.max);
    let layout = Layout::right_to_left(Align::Center);
    // A child that isn't allocated in `ui`, since the row has already taken the space.
    let mut badges = ui.new_child(UiBuilder::new().max_rect(area).layout(layout));
    add_badges(&mut badges);
    let used = badges.min_rect();
    (used.width() > 0.0).then_some(used)
}

/// Selected entries' titles are brighter, to read well on the accent.
pub fn title_color(palette: &Palette, selection: RowSelection) -> Color32 {
    match selection {
        RowSelection::Shown | RowSelection::Selected => palette.text_strong,
        RowSelection::NotSelected => palette.text,
    }
}
