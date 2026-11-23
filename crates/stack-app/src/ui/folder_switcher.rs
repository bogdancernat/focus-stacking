//! The shown folder's row at the top of the library. Clicking it unfolds the
//! library's folders over the stacks, to show another.

use eframe::egui;
use egui::{Popup, PopupCloseBehavior, RectAlign};
use egui_phosphor::regular as icons;

use crate::display_text::display_name;
use crate::folder_summaries::FolderSummaries;
use crate::library_folders::{LibraryFolder, LibraryFolders};
use crate::ui::folder_list;
use crate::ui::library::LibraryAction;
use crate::ui::library_row::{self, Leading, RowSelection};
use crate::ui::theme;
use crate::ui::two_line_text::TwoLineText;
use crate::ui::widgets;

/// Space between the shown folder's row and the folders unfolded under it.
const UNFOLDED_GAP: f32 = 4.0;

/// Shows the row of `shown`, the folder whose stacks show, and the library's
/// `folders` under it while unfolded. Picking one, or clicking outside, folds them.
/// Returns what the user asked for on a folder, if anything.
pub fn show(
    ui: &mut egui::Ui,
    shown: &LibraryFolder,
    folders: &LibraryFolders,
    summaries: &FolderSummaries,
) -> Option<LibraryAction> {
    let palette = theme::palette(ui.ctx());
    let name = display_name(&shown.path);
    let subtitle = folder_list::subtitle(shown, summaries.get(&shown.path));
    let text = TwoLineText {
        title: &name,
        subtitle: &subtitle,
    };
    let leading = Leading::Icon(icons::FOLDER_OPEN, palette.accent);
    let entry = library_row::show(ui, RowSelection::NotSelected, leading, &text, |ui| {
        ui.label(widgets::icon(icons::CARET_UP_DOWN).color(palette.text_weak));
    });
    let response = entry.response.on_hover_text(format!(
        "{}\nClick to switch folders.",
        shown.path.display()
    ));
    let unfolded = Popup::from_toggle_button_response(&response)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .align(RectAlign::BOTTOM_START)
        .gap(UNFOLDED_GAP)
        .width(response.rect.width())
        .style(theme::menu_style)
        .show(|ui| {
            let action = folder_list::show(ui, folders, summaries, Some(&shown.path));
            if action.is_some() {
                ui.close();
            }
            action
        });
    unfolded.and_then(|unfolded| unfolded.inner)
}
