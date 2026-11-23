//! The library's folders, at the top of the library panel while none is shown, and
//! unfolded from the shown one's row to switch. The shown one is lit.

use std::path::Path;

use eframe::egui;
use egui::ScrollArea;
use egui_phosphor::regular as icons;

use crate::display_text::{display_name, display_path};
use crate::folder_summaries::{FolderSummaries, FolderSummary};
use crate::library_folders::{LibraryFolder, LibraryFolders, Presence};
use crate::ui::library::LibraryAction;
use crate::ui::library_row::{self, ICON_ROW_HEIGHT, Leading, ROW_GAP, RowSelection};
use crate::ui::theme;
use crate::ui::two_line_text::TwoLineText;
use crate::ui::widgets;

/// How many folders the list shows before it scrolls, so the stacks under it keep
/// most of the panel.
const VISIBLE_FOLDERS: f32 = 5.0;

/// Shows the folders, each with what it held when last shown in `summaries`, lighting
/// the one at `shown`. Returns what the user asked for on one, by click or context
/// menu. Its heading is the caller's.
pub fn show(
    ui: &mut egui::Ui,
    folders: &LibraryFolders,
    summaries: &FolderSummaries,
    shown: Option<&Path>,
) -> Option<LibraryAction> {
    let max_height = VISIBLE_FOLDERS * (ICON_ROW_HEIGHT + ROW_GAP);
    ScrollArea::vertical()
        .id_salt("library_folders")
        .max_height(max_height)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = ROW_GAP;
            let mut action = None;
            for folder in folders.iter() {
                let summary = summaries.get(&folder.path);
                if let Some(picked) = folder_entry(ui, folder, summary, shown) {
                    action = Some(picked);
                }
            }
            action
        })
        .inner
}

/// One folder: its name over its `summary`, or where it is if it was never shown, or
/// that it can't be found. Hovering it shows its full path.
fn folder_entry(
    ui: &mut egui::Ui,
    folder: &LibraryFolder,
    summary: Option<FolderSummary>,
    shown: Option<&Path>,
) -> Option<LibraryAction> {
    let is_shown = shown == Some(folder.path.as_path());
    let palette = theme::palette(ui.ctx());
    let (selection, glyph, color) = match (is_shown, folder.presence) {
        (true, _) => (RowSelection::Shown, icons::FOLDER_OPEN, palette.accent),
        (false, Presence::Found) => (RowSelection::NotSelected, icons::FOLDER, palette.text_weak),
        (false, Presence::Missing) => (
            RowSelection::NotSelected,
            icons::FOLDER_DASHED,
            palette.warning,
        ),
    };
    let name = display_name(&folder.path);
    let subtitle = subtitle(folder, summary);
    let text = TwoLineText {
        title: &name,
        subtitle: &subtitle,
    };
    let entry = library_row::show(ui, selection, Leading::Icon(glyph, color), &text, |_| {});
    let response = entry
        .response
        .on_hover_text(folder.path.display().to_string());
    let clicked = response
        .clicked()
        .then(|| LibraryAction::ShowFolder(folder.path.clone()));
    context_menu(&response, &folder.path).or(clicked)
}

/// What `folder`'s entry says under its name: its `summary`, or where it is if it was
/// never shown, or that it can't be found.
pub fn subtitle(folder: &LibraryFolder, summary: Option<FolderSummary>) -> String {
    match (folder.presence, summary) {
        (Presence::Found, Some(summary)) => summary.to_string(),
        (Presence::Found, None) => folder.path.parent().map(display_path).unwrap_or_default(),
        (Presence::Missing, _) => "Not found. Is its card or drive connected?".to_owned(),
    }
}

/// The right-click menu of the folder at `path`. Returns the action picked from it.
fn context_menu(response: &egui::Response, path: &Path) -> Option<LibraryAction> {
    let mut picked = None;
    widgets::context_menu(response, |ui| {
        let text = theme::palette(ui.ctx()).text;
        let label = widgets::icon_and_text(icons::FOLDER_MINUS, "Remove from Library", text);
        if ui
            .button(label)
            .on_hover_text("Stop showing the folder here. Its files stay where they are.")
            .clicked()
        {
            picked = Some(LibraryAction::RemoveFolder(path.to_owned()));
            ui.close();
        }
    });
    picked
}
