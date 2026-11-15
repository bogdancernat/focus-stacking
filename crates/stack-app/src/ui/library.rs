//! Left panel: the opened folder, with its focus stacks and single images.

use eframe::egui;
use egui::{Button, Key, KeyboardShortcut, Modifiers, Vec2};
use egui_phosphor::regular as icons;
use stack_core::Progress;

use crate::display_text::display_name;
use crate::opened_folder::{FolderContents, OpenedFolder};
use crate::ui::library_groups;
use crate::ui::theme;
use crate::ui::widgets;

/// <kbd>Cmd</kbd>+<kbd>O</kbd>, as in `PLAN.md` §7.
const OPEN_FOLDER_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);

/// Something the user asked for in the library panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryAction {
    /// Pick a folder and open it.
    OpenFolder,
    /// Show the stack at this index in the filmstrip, and its first frame in the viewer.
    SelectStack(usize),
    /// Show the single image at this index in the viewer.
    SelectSingle(usize),
}

pub fn show(ui: &mut egui::Ui, folder: Option<&OpenedFolder>) -> Option<LibraryAction> {
    let shortcut_pressed = ui.input_mut(|input| input.consume_shortcut(&OPEN_FOLDER_SHORTCUT));

    let panel_action = egui::Panel::left("library")
        .resizable(true)
        .default_size(theme::SIDE_PANEL_WIDTH)
        .size_range(theme::SIDE_PANEL_WIDTH_RANGE)
        .frame(theme::panel_frame())
        .show(ui, |ui| {
            ui.heading("Library");
            ui.add_space(theme::SECTION_GAP);
            let open_clicked = open_folder_button(ui).clicked();

            let selected = match folder {
                Some(folder) => folder_contents(ui, folder),
                None => {
                    no_folder_hint(ui);
                    None
                }
            };
            let open_folder = open_clicked.then_some(LibraryAction::OpenFolder);
            open_folder.or(selected)
        })
        .inner;

    let shortcut_action = shortcut_pressed.then_some(LibraryAction::OpenFolder);
    shortcut_action.or(panel_action)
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

/// Shows the folder's groups. Returns the entry the user clicked, if any.
fn folder_contents(ui: &mut egui::Ui, folder: &OpenedFolder) -> Option<LibraryAction> {
    ui.add_space(theme::SECTION_GAP);
    let name = display_name(&folder.path);
    ui.label(widgets::icon_and_text(icons::FOLDER, &name, theme::TEXT))
        .on_hover_text(folder.path.display().to_string());

    match &folder.contents {
        FolderContents::Scanning(job) => {
            scanning_hint(ui, job.progress());
            None
        }
        FolderContents::Scanned(scanned) if scanned.is_empty() => {
            widgets::section_heading(ui, "Stacks");
            ui.weak("No .ORF files in this folder.");
            None
        }
        FolderContents::Scanned(scanned) => {
            library_groups::show(ui, scanned, &folder.thumbnails, folder.selection)
        }
    }
}

fn scanning_hint(ui: &mut egui::Ui, progress: Option<Progress>) {
    widgets::section_heading(ui, "Stacks");
    let text = match progress {
        Some(progress) => format!(
            "Reading metadata… {}/{}",
            progress.completed, progress.total
        ),
        None => "Scanning…".to_owned(),
    };
    ui.horizontal(|ui| {
        ui.spinner();
        ui.weak(text);
    });
}
