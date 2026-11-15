//! One clickable library entry, with a highlight behind it.

use eframe::egui;
use egui::{Color32, Sense, Shape};

use crate::ui::theme;

/// Whether a library entry is the selected one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowSelection {
    Selected,
    NotSelected,
}

/// Lays out a library entry in a row, with a clickable highlight behind it.
///
/// The row also answers right-clicks, so callers can attach a context menu to it.
pub fn show(
    ui: &mut egui::Ui,
    selection: RowSelection,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    // The highlight's size is known only after layout, so reserve its place behind the contents.
    let background = ui.painter().add(Shape::Noop);
    let contents = ui.horizontal(add_contents).response;
    let rect = contents.rect.expand(theme::ROW_PADDING);
    // Not focusable, so ← / → keep stepping through frames after a row is clicked.
    let response = ui.interact(rect, contents.id.with("row"), Sense::CLICK);

    // An open context menu keeps its row lit, so it is clear which entry the menu acts on.
    let is_lit = response.hovered() || response.context_menu_opened();
    let fill = match selection {
        RowSelection::Selected => theme::SELECTION_FILL,
        RowSelection::NotSelected if is_lit => theme::ROW_HOVER_FILL,
        RowSelection::NotSelected => Color32::TRANSPARENT,
    };
    let highlight = Shape::rect_filled(rect, theme::THUMBNAIL_CORNER_RADIUS, fill);
    ui.painter().set(background, highlight);
    // Keeps neighbouring highlights from touching.
    ui.add_space(theme::ROW_PADDING);
    response
}
