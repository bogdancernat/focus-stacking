//! Left panel: the library's folders, then the focus stacks and single images of the
//! one shown.

use std::path::PathBuf;

use eframe::egui;
use stack_core::Progress;

use crate::exported_files::ExportedFiles;
use crate::folder_summaries::FolderSummaries;
use crate::library_folders::LibraryFolders;
use crate::opened_folder::{FolderContents, OpenedFolder};
use crate::selected_entries::{EntryClick, SelectedEntries};
use crate::stack_filter::StackFilter;
use crate::stack_names::StackNames;
use crate::stack_result::StackResults;
use crate::ui::action_row::Offer;
use crate::ui::entry_thumbnails::EntryThumbnails;
use crate::ui::folder_list;
use crate::ui::folder_switcher;
use crate::ui::glass::Glass;
use crate::ui::headings;
use crate::ui::library_empty;
use crate::ui::library_groups::{self, LibraryMarks};
use crate::ui::library_header::{self, ADD_FOLDER_SHORTCUT};
use crate::ui::result_badge::ResultBadge;
use crate::ui::side_grip::Side;
use crate::ui::stacks_heading::SELECT_ALL_SHORTCUT;

/// Space above the line telling that the folder is being scanned or is empty.
const HINT_GAP: f32 = 16.0;

/// What the library panel shows.
pub struct Library<'a> {
    /// The folders in the library.
    pub folders: &'a LibraryFolders,
    /// What each folder held when last shown.
    pub summaries: &'a FolderSummaries,
    /// The library folder shown, if any.
    pub folder: Option<&'a OpenedFolder>,
    /// The finished stacks.
    pub results: &'a StackResults,
    /// Each stack's result badge, by index.
    pub badges: Vec<Option<ResultBadge>>,
    /// The stack being stacked, if any, marked with a spinner.
    pub stacking: Option<usize>,
    /// The names the user gave stacks.
    pub names: &'a StackNames,
    /// The file each stack was last exported to.
    pub exported: &'a ExportedFiles,
    /// The Stack action for several selected stacks, shown under their pile.
    pub pile_offer: Option<Offer>,
}

impl Library<'_> {
    /// What the library marks on the entries of `folder`, the folder it shows.
    pub fn marks<'a>(&'a self, folder: &'a OpenedFolder) -> LibraryMarks<'a> {
        LibraryMarks {
            shown: folder.selection,
            selected_stacks: &folder.selected_stacks,
            selected_singles: &folder.selected_singles,
            results: self.results,
            badges: &self.badges,
            stacking: self.stacking,
            names: self.names,
            exported: self.exported,
            filter: folder.stack_filter,
        }
    }
}

/// Something the user asked for in the library panel, or on a stack in the viewer's
/// grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryAction {
    /// Pick folders, add them to the library, and show the first.
    AddFolder,
    /// Show the library folder at this path.
    ShowFolder(PathBuf),
    /// Take the folder at this path out of the library. Its files stay.
    RemoveFolder(PathBuf),
    /// Change the selected stacks as a click on the stack at this index asks. The
    /// shown stack's frames fill the filmstrip and its first frame the viewer.
    SelectStack(usize, EntryClick),
    /// Change the selected single images as a click on the one at this index asks. The
    /// viewer shows one, or scatters several.
    SelectSingle(usize, EntryClick),
    /// Delete the result of the stack at this index, from memory and the cache.
    RemoveResult(usize),
    /// Show the file the stack at this index was last exported to in the Finder.
    ShowInFinder(usize),
    /// Move the files of the stacks at these indices to the Trash, once the user confirms.
    DeleteStacks(SelectedEntries),
    /// Move the single images at these indices to the Trash, once the user confirms.
    DeleteSingles(SelectedEntries),
    /// Name the stack at this index; a blank name takes its name away.
    RenameStack(usize, String),
    /// Select only the stack at this index and show it in the viewer, leaving the grid.
    OpenStack(usize),
    /// Select every entry of the kind that is shown: stacks, or single images.
    SelectAll,
    /// Select every stack the library shows through its filter.
    SelectAllStacks,
    /// Show only the stacks this filter keeps.
    FilterStacks(StackFilter),
}

/// Shows the panel. Returns what the user asked for in it, if anything.
pub fn show(ui: &mut egui::Ui, glass: &mut Glass, library: &Library<'_>) -> Option<LibraryAction> {
    let add_pressed = ui.input_mut(|input| input.consume_shortcut(&ADD_FOLDER_SHORTCUT));
    // While a stack is being renamed, Cmd+A selects its name's text instead.
    let typing = ui.ctx().text_edit_focused();
    let select_all_pressed =
        !typing && ui.input_mut(|input| input.consume_shortcut(&SELECT_ALL_SHORTCUT));

    let panel_action = glass.side_panel(ui, Side::Left, "library", |ui| {
        let add_clicked = library_header::title_row(ui);
        let contents = if library.folders.is_empty() {
            library_empty::show(ui).then_some(LibraryAction::AddFolder)
        } else {
            library_contents(ui, library)
        };
        add_clicked.then_some(LibraryAction::AddFolder).or(contents)
    });

    if add_pressed {
        Some(LibraryAction::AddFolder)
    } else if select_all_pressed {
        Some(LibraryAction::SelectAll)
    } else {
        panel_action
    }
}

/// The folders, folded into the shown one's row once one is shown, then the shown
/// folder's groups. Returns what the user asked for in them, if anything.
fn library_contents(ui: &mut egui::Ui, library: &Library<'_>) -> Option<LibraryAction> {
    let shown = library.folder.map(|folder| folder.path.as_path());
    let shown_entry = shown.and_then(|path| library.folders.get(path));
    let folder_action = match shown_entry {
        Some(entry) => folder_switcher::show(ui, entry, library.folders, library.summaries),
        None => {
            headings::group(ui, "Library", library.folders.len());
            folder_list::show(ui, library.folders, library.summaries, shown)
        }
    };
    let picked = match library.folder {
        Some(folder) => folder_contents(ui, folder, library),
        None => {
            ui.add_space(HINT_GAP);
            ui.weak("Select a folder to see its stacks.");
            None
        }
    };
    folder_action.or(picked)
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
            let marks = library.marks(folder);
            let thumbnails = EntryThumbnails {
                frames: &folder.thumbnails,
                results: &folder.result_thumbnails,
            };
            library_groups::show(ui, scanned, &thumbnails, &marks)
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
