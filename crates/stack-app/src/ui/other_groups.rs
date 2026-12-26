//! The library's groups after its stacks: single images and unreadable files.

use eframe::egui;
use egui_phosphor::regular as icons;
use stack_core::{Frame, UnreadableFile};

use crate::display_text::{display_name, error_message};
use crate::selection::Selection;
use crate::ui::entry_thumbnails::EntryThumbnails;
use crate::ui::headings;
use crate::ui::library::LibraryAction;
use crate::ui::library_groups::{self, LibraryMarks};
use crate::ui::library_row::RowSelection;
use crate::ui::single_row;
use crate::ui::theme;
use crate::ui::widgets;

/// Shows the single images, if there are any: without them, neither the group nor
/// its heading shows. Returns the action the user picked on one, by click or
/// context menu.
pub fn singles(
    ui: &mut egui::Ui,
    singles: &[Frame],
    thumbnails: &EntryThumbnails<'_>,
    marks: &LibraryMarks<'_>,
) -> Option<LibraryAction> {
    if singles.is_empty() {
        return None;
    }
    headings::group(ui, "Single images", singles.len());
    let mut action = None;
    for (index, frame) in singles.iter().enumerate() {
        let selection = match marks.shown {
            Some(Selection::Single(shown)) if shown == index => RowSelection::Shown,
            _ if marks.selected_singles.contains(index) => RowSelection::Selected,
            _ => RowSelection::NotSelected,
        };
        let response = single_row::show(ui, frame, thumbnails.frames, selection);
        if response.clicked() {
            let click = library_groups::entry_click(ui.input(|input| input.modifiers));
            action = Some(LibraryAction::SelectSingle(index, click));
        }
        if let Some(picked) = single_row::context_menu(&response, index, marks.selected_singles) {
            action = Some(picked);
        }
    }
    action
}

/// Shows the files that couldn't be read, each with why on hover.
pub fn unreadable(ui: &mut egui::Ui, files: &[UnreadableFile]) {
    headings::group(ui, "Unreadable files", files.len());
    let error = theme::palette(ui.ctx()).error;
    for file in files {
        let name = display_name(&file.path);
        ui.label(widgets::icon_and_text(icons::FILE_X, &name, error))
            .on_hover_text(error_message(&file.error));
    }
}
