//! Left panel: the opened folder, with its focus stacks and single images.

use eframe::egui;
use egui::{Button, Key, KeyboardShortcut, Modifiers, Vec2};
use egui_phosphor::regular as icons;
use stack_core::Progress;

use crate::display_text::display_name;
use crate::opened_folder::{FolderContents, OpenedFolder};
use crate::selected_stacks::StackClick;
use crate::stack_result::StackResults;
use crate::ui::glass::Glass;
use crate::ui::library_groups;
use crate::ui::side_grip::Side;
use crate::ui::theme;
use crate::ui::widgets;

/// <kbd>Cmd</kbd>+<kbd>O</kbd>, as in `PLAN.md` §7.
const OPEN_FOLDER_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);

/// <kbd>Cmd</kbd>+<kbd>Shift</kbd>+<kbd>Enter</kbd>: Stack with Shift, for many stacks.
/// The library reads it before the inspector reads <kbd>Cmd</kbd>+<kbd>Enter</kbd>,
/// which egui would also match while Shift is held.
const STACK_ALL_SHORTCUT: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Enter);

/// Which stacks the Stack All button stacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchScope {
    /// Every stack in the folder, this many.
    All(usize),
    /// The stacks selected in the library, this many, at least two.
    Selected(usize),
}

/// What the Stack All button can do right now.
pub enum BatchButton {
    /// Nothing can be stacked now, for this reason, shown as the button's tooltip.
    Unavailable(&'static str),
    /// These stacks can be stacked.
    Ready(BatchScope),
}

/// Something the user asked for in the library panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryAction {
    /// Pick a folder and open it.
    OpenFolder,
    /// Change the selected stacks as a click on the stack at this index asks. The
    /// shown stack's frames fill the filmstrip and its first frame the viewer.
    SelectStack(usize, StackClick),
    /// Show the single image at this index in the viewer.
    SelectSingle(usize),
    /// Delete the result of the stack at this index, from memory and the cache.
    RemoveResult(usize),
    /// Move the files of the stack at this index to the Trash, once the user confirms.
    DeleteStack(usize),
    /// Stack the selected stacks, or all of them, and save each result as a TIFF.
    StackAll,
}

/// Shows the panel, marking the stacks that have one of `results`.
/// Returns what the user asked for in it, if anything.
pub fn show(
    ui: &mut egui::Ui,
    glass: &mut Glass,
    folder: Option<&OpenedFolder>,
    results: &StackResults,
    batch: &BatchButton,
) -> Option<LibraryAction> {
    let shortcut_pressed = ui.input_mut(|input| input.consume_shortcut(&OPEN_FOLDER_SHORTCUT));
    // Taken whether or not the button is ready, so it never starts a single stack.
    let stack_all_pressed = ui.input_mut(|input| input.consume_shortcut(&STACK_ALL_SHORTCUT));
    let stack_all_shortcut = matches!(batch, BatchButton::Ready(_)) && stack_all_pressed;

    let panel_action = glass.side_panel(ui, Side::Left, "library", |ui| {
        ui.heading("Library");
        ui.add_space(theme::SECTION_GAP);
        let open_clicked = open_folder_button(ui).clicked();
        let stack_all = stack_all_button(ui, batch).then_some(LibraryAction::StackAll);

        let selected = match folder {
            Some(folder) => folder_contents(ui, folder, results),
            None => {
                no_folder_hint(ui);
                None
            }
        };
        let open_folder = open_clicked.then_some(LibraryAction::OpenFolder);
        open_folder.or(stack_all).or(selected)
    });

    let shortcut_action = if shortcut_pressed {
        Some(LibraryAction::OpenFolder)
    } else {
        stack_all_shortcut.then_some(LibraryAction::StackAll)
    };
    shortcut_action.or(panel_action)
}

/// The Stack All button, named for the stacks it stacks. Returns whether it was clicked.
fn stack_all_button(ui: &mut egui::Ui, batch: &BatchButton) -> bool {
    let shortcut = ui.ctx().format_shortcut(&STACK_ALL_SHORTCUT);
    let size = Vec2::new(ui.available_width(), 0.0);
    let (label, hint) = match batch {
        BatchButton::Unavailable(reason) => ("Stack All".to_owned(), *reason),
        BatchButton::Ready(BatchScope::All(count)) => (
            format!("Stack All ({count})"),
            "Stack every stack and save each result as a TIFF. \
            Cmd-click or Shift-click stacks to stack only those.",
        ),
        BatchButton::Ready(BatchScope::Selected(count)) => (
            format!("Stack Selected ({count})"),
            "Stack the selected stacks and save each result as a TIFF.",
        ),
    };
    let button = Button::new((widgets::icon(icons::STACK_PLUS), label))
        .shortcut_text(shortcut)
        .min_size(size);
    match batch {
        BatchButton::Unavailable(_) => {
            ui.add_enabled(false, button).on_disabled_hover_text(hint);
            false
        }
        BatchButton::Ready(_) => ui.add(button).on_hover_text(hint).clicked(),
    }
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

/// Shows the folder's groups. Returns what the user asked for in them, if anything.
fn folder_contents(
    ui: &mut egui::Ui,
    folder: &OpenedFolder,
    results: &StackResults,
) -> Option<LibraryAction> {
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
            let selection = library_groups::LibrarySelection {
                shown: folder.selection,
                stacks: &folder.selected_stacks,
            };
            library_groups::show(ui, scanned, &folder.thumbnails, &selection, results)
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
