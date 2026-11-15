//! Left panel: the opened folder and its RAW files.
//!
//! Lists file names for now. Grouping them into stacks comes later in M1.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use eframe::egui;
use egui::{Button, Key, KeyboardShortcut, Modifiers, ScrollArea, TextStyle, Vec2};
use egui_phosphor::regular as icons;

use crate::opened_folder::{FolderContents, OpenedFolder};
use crate::ui::theme;
use crate::ui::widgets;

/// <kbd>Cmd</kbd>+<kbd>O</kbd>, as in `PLAN.md` §7.
const OPEN_FOLDER_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);

/// Something the user asked for in the library panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryAction {
    /// Pick a folder and open it.
    OpenFolder,
}

pub fn show(ui: &mut egui::Ui, folder: Option<&OpenedFolder>) -> Option<LibraryAction> {
    let shortcut_pressed = ui.input_mut(|input| input.consume_shortcut(&OPEN_FOLDER_SHORTCUT));

    let button_clicked = egui::Panel::left("library")
        .resizable(true)
        .default_size(theme::SIDE_PANEL_WIDTH)
        .size_range(theme::SIDE_PANEL_WIDTH_RANGE)
        .frame(theme::panel_frame())
        .show(ui, |ui| {
            ui.heading("Library");
            ui.add_space(theme::SECTION_GAP);
            let clicked = open_folder_button(ui).clicked();

            match folder {
                Some(folder) => folder_contents(ui, folder),
                None => no_folder_hint(ui),
            }
            clicked
        })
        .inner;

    (button_clicked || shortcut_pressed).then_some(LibraryAction::OpenFolder)
}

fn open_folder_button(ui: &mut egui::Ui) -> egui::Response {
    let label = (widgets::icon(icons::FOLDER_OPEN), "Open Folder…");
    let shortcut = ui.ctx().format_shortcut(&OPEN_FOLDER_SHORTCUT);
    let size = Vec2::new(ui.available_width(), 0.0);
    ui.add(Button::new(label).shortcut_text(shortcut).min_size(size))
}

fn no_folder_hint(ui: &mut egui::Ui) {
    widgets::section_heading(ui, "Stacks");
    ui.weak("Open a folder to find its focus stacks.");

    widgets::section_heading(ui, "Single images");
    ui.weak("None");
}

fn folder_contents(ui: &mut egui::Ui, folder: &OpenedFolder) {
    ui.add_space(theme::SECTION_GAP);
    let name = display_name(&folder.path);
    ui.label(widgets::icon_and_text(icons::FOLDER, &name, theme::TEXT))
        .on_hover_text(folder.path.display().to_string());

    widgets::section_heading(ui, "RAW files");
    match &folder.contents {
        FolderContents::Scanning(_) => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.weak("Scanning…");
            });
        }
        FolderContents::Scanned(files) if files.is_empty() => {
            ui.weak("No .ORF files in this folder.");
        }
        FolderContents::Scanned(files) => file_list(ui, files),
    }
}

fn file_list(ui: &mut egui::Ui, files: &[PathBuf]) {
    ui.weak(format!("{} files", files.len()));

    // Only the visible rows are laid out, so a full card dump stays cheap.
    let row_height = ui.text_style_height(&TextStyle::Body);
    ScrollArea::vertical()
        .auto_shrink(false)
        .show_rows(ui, row_height, files.len(), |ui, rows| {
            for path in &files[rows] {
                ui.label(display_name(path));
            }
        });
}

/// The last component of `path`, or the whole path for a root such as `/`.
fn display_name(path: &Path) -> Cow<'_, str> {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
}
