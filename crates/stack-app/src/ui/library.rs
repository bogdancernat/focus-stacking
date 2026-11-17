//! Left panel: the opened folder, with its focus stacks and single images.

use eframe::egui;
use egui::{Button, RichText, Vec2};
use egui_phosphor::regular as icons;
use stack_core::Progress;

use crate::opened_folder::{FolderContents, OpenedFolder};
use crate::selected_stacks::StackClick;
use crate::stack_names::StackNames;
use crate::stack_result::StackResults;
use crate::ui::fonts;
use crate::ui::glass::Glass;
use crate::ui::library_footer::{self, BatchButton, STACK_ALL_SHORTCUT};
use crate::ui::library_groups::{self, LibraryMarks};
use crate::ui::library_header::{self, OPEN_FOLDER_SHORTCUT};
use crate::ui::side_grip::Side;
use crate::ui::theme;
use crate::ui::widgets;

/// How far down the empty panel its hint starts, as a fraction of the free height:
/// a little above the middle, where the eye expects it.
const EMPTY_STATE_TOP: f32 = 0.3;
/// Size of the empty panel's folder icon: smaller than the viewer's, as the panel is narrow.
const EMPTY_STATE_ICON_SIZE: f32 = 44.0;
/// Space between the lines of the hint and its button.
const EMPTY_STATE_GAP: f32 = 12.0;
/// Size of the empty panel's Open Folder button.
const EMPTY_STATE_BUTTON_SIZE: Vec2 = Vec2::new(150.0, 30.0);
/// Space above the line telling that the folder is being scanned or is empty.
const HINT_GAP: f32 = 16.0;

/// What the library panel shows.
pub struct Library<'a> {
    /// The opened folder, if any.
    pub folder: Option<&'a OpenedFolder>,
    /// The finished stacks, marked with a check.
    pub results: &'a StackResults,
    /// The stack being stacked, if any, marked with a spinner.
    pub stacking: Option<usize>,
    /// The names the user gave stacks.
    pub names: &'a StackNames,
    pub batch: BatchButton,
}

/// Something the user asked for in the library panel.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// Move the single image at this index to the Trash, once the user confirms.
    DeleteSingle(usize),
    /// Name the stack at this index; a blank name takes its name away.
    RenameStack(usize, String),
    /// Stack the selected stacks, or all of them, and save each result as a TIFF.
    StackAll,
}

/// Shows the panel. Returns what the user asked for in it, if anything.
pub fn show(ui: &mut egui::Ui, glass: &mut Glass, library: &Library<'_>) -> Option<LibraryAction> {
    let open_pressed = ui.input_mut(|input| input.consume_shortcut(&OPEN_FOLDER_SHORTCUT));
    // Taken whether or not the button is ready, so it never starts a single stack.
    let stack_all_pressed = ui.input_mut(|input| input.consume_shortcut(&STACK_ALL_SHORTCUT));
    let stack_all_ready = matches!(library.batch, BatchButton::Ready(_));

    let panel_action = glass.side_panel(ui, Side::Left, "library", |ui| {
        let open_clicked = library_header::title_row(ui);
        let contents = match library.folder {
            Some(folder) => {
                // The footer goes first, so the list fills the space left above it.
                let stack_all = library_footer::show(ui, &library.batch);
                library_header::folder_card(ui, &folder.path);
                let picked = folder_contents(ui, folder, library);
                stack_all.then_some(LibraryAction::StackAll).or(picked)
            }
            None => no_folder(ui).then_some(LibraryAction::OpenFolder),
        };
        open_clicked
            .then_some(LibraryAction::OpenFolder)
            .or(contents)
    });

    if open_pressed {
        Some(LibraryAction::OpenFolder)
    } else if stack_all_pressed && stack_all_ready {
        Some(LibraryAction::StackAll)
    } else {
        panel_action
    }
}

/// An invitation to open a folder, centred in the panel. Returns whether its button
/// was clicked.
fn no_folder(ui: &mut egui::Ui) -> bool {
    ui.add_space(ui.available_height() * EMPTY_STATE_TOP);
    ui.vertical_centered(|ui| {
        let icon = RichText::new(icons::FOLDER_SIMPLE_DASHED)
            .family(fonts::icons())
            .size(EMPTY_STATE_ICON_SIZE)
            .color(theme::TEXT_FAINT);
        ui.label(icon);
        ui.add_space(EMPTY_STATE_GAP);
        let title = RichText::new("No folder open")
            .family(fonts::semibold())
            .color(theme::TEXT);
        ui.label(title);
        ui.label(
            RichText::new("Open a folder of .ORF files, or drop one here.")
                .small()
                .weak(),
        );
        ui.add_space(EMPTY_STATE_GAP);
        let glyph = widgets::icon(icons::FOLDER_OPEN).color(theme::TEXT_ON_ACCENT);
        let label = RichText::new("Open Folder…").color(theme::TEXT_ON_ACCENT);
        let button = Button::new((glyph, label))
            .fill(theme::ACCENT)
            .corner_radius(theme::ROW_CORNER_RADIUS)
            .min_size(EMPTY_STATE_BUTTON_SIZE);
        ui.add(button).clicked()
    })
    .inner
}

/// Shows the folder's groups. Returns what the user asked for in them, if anything.
fn folder_contents(
    ui: &mut egui::Ui,
    folder: &OpenedFolder,
    library: &Library<'_>,
) -> Option<LibraryAction> {
    match &folder.contents {
        FolderContents::Scanning(job) => {
            scanning_hint(ui, job.progress());
            None
        }
        FolderContents::Scanned(scanned) if scanned.is_empty() => {
            ui.add_space(HINT_GAP);
            ui.weak("No .ORF files in this folder.");
            None
        }
        FolderContents::Scanned(scanned) => {
            let marks = LibraryMarks {
                shown: folder.selection,
                selected_stacks: &folder.selected_stacks,
                results: library.results,
                stacking: library.stacking,
                names: library.names,
            };
            library_groups::show(ui, scanned, &folder.thumbnails, &marks)
        }
    }
}

fn scanning_hint(ui: &mut egui::Ui, progress: Option<Progress>) {
    ui.add_space(HINT_GAP);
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
