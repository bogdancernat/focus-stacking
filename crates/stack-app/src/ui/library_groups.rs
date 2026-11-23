//! The library's grouped file list: focus stacks, single images and unreadable files.

use eframe::egui;
use egui::ScrollArea;

use crate::display_text::stack_title;
use crate::exported_files::ExportedFiles;
use crate::scanned_folder::ScannedFolder;
use crate::selected_stacks::{SelectedStacks, StackClick};
use crate::selection::Selection;
use crate::stack_filter::StackFilter;
use crate::stack_names::StackNames;
use crate::stack_result::StackResults;
use crate::ui::entry_thumbnails::EntryThumbnails;
use crate::ui::library::LibraryAction;
use crate::ui::library_row::{ROW_GAP, RowSelection};
use crate::ui::other_groups;
use crate::ui::result_badge::ResultBadge;
use crate::ui::stack_filter_chips;
use crate::ui::stack_rename::StackRename;
use crate::ui::stack_row::{self, StackActivity, StackRow};
use crate::ui::stacks_heading;

/// What the library marks on its entries.
pub struct LibraryMarks<'a> {
    /// The entry the viewer shows.
    pub shown: Option<Selection>,
    /// The selected stacks, lit in the list.
    pub selected_stacks: &'a SelectedStacks,
    /// The finished stacks, whose menus offer to remove their result.
    pub results: &'a StackResults,
    /// Each stack's result badge, by index.
    pub badges: &'a [Option<ResultBadge>],
    /// The stack being stacked, if any, marked with a spinner.
    pub stacking: Option<usize>,
    /// The names the user gave stacks.
    pub names: &'a StackNames,
    /// The file each stack was last exported to.
    pub exported: &'a ExportedFiles,
    /// Which stacks show.
    pub filter: StackFilter,
}

/// Shows the stacks, single images and unreadable files.
/// Returns what the user asked for with a click or a context menu, if anything.
pub fn show(
    ui: &mut egui::Ui,
    folder: &ScannedFolder,
    thumbnails: &EntryThumbnails<'_>,
    marks: &LibraryMarks<'_>,
) -> Option<LibraryAction> {
    let scroll = ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = ROW_GAP;
        let stack = stacks_group(ui, folder, thumbnails, marks);
        let single = other_groups::singles(ui, &folder.groups.singles, thumbnails, marks.shown);
        if !folder.unreadable.is_empty() {
            other_groups::unreadable(ui, &folder.unreadable);
        }
        stack.or(single)
    });
    scroll.inner
}

/// Shows the stacks the filter keeps, under chips to change it. Returns the action
/// the user picked on one, by click, context menu or renaming it, or on the chips.
fn stacks_group(
    ui: &mut egui::Ui,
    folder: &ScannedFolder,
    thumbnails: &EntryThumbnails<'_>,
    marks: &LibraryMarks<'_>,
) -> Option<LibraryAction> {
    let stacks = &folder.groups.stacks;
    let shown = marks.filter.kept(marks.badges);
    let select_all = stacks_heading::show(ui, stacks.len(), &shown, marks.selected_stacks);
    if stacks.is_empty() {
        ui.weak(StackFilter::All.empty_text());
        return None;
    }
    let filtered = stack_filter_chips::show(ui, marks.filter, marks.badges);
    if shown.is_empty() {
        ui.weak(marks.filter.empty_text());
    }
    let rename = StackRename::current(ui.ctx());
    let mut action = filtered.map(LibraryAction::FilterStacks);
    for index in shown {
        let renaming = rename.clone().filter(|rename| rename.stack == index);
        if let Some(picked) = stack_entry(ui, folder, index, thumbnails, marks, renaming) {
            action = Some(picked);
        }
    }
    action.or(select_all)
}

/// Shows the stack at `index`, with a field over its title if `renaming` it.
/// Returns the action the user picked on it, if any.
fn stack_entry(
    ui: &mut egui::Ui,
    folder: &ScannedFolder,
    index: usize,
    thumbnails: &EntryThumbnails<'_>,
    marks: &LibraryMarks<'_>,
    renaming: Option<StackRename>,
) -> Option<LibraryAction> {
    let stack = folder.groups.stacks.get(index)?;
    let key = folder.key(index);
    let name = key.and_then(|key| marks.names.get(key));
    let exported = key.and_then(|key| marks.exported.get(key));
    let title = stack_title(index + 1, name);
    let result = marks.results.get(index);
    let included = folder
        .excluded(index)
        .map_or(stack.frames.len(), |excluded| {
            excluded.included_count(stack.frames.len())
        });
    let activity = if marks.stacking == Some(index) {
        StackActivity::Stacking
    } else {
        StackActivity::Idle
    };
    let row = StackRow {
        // The field shows the title while it's being edited.
        title: if renaming.is_some() { "" } else { &title },
        stack,
        included,
        thumbnail: thumbnails.of_stack(stack, key),
        badge: marks.badges.get(index).copied().flatten(),
        activity,
    };
    let entry = stack_row::show(ui, &row, stack_selection(marks, index));
    let renamed = renaming
        .and_then(|rename| rename.show(ui, entry.title))
        .map(|name| LibraryAction::RenameStack(index, name));
    if entry.response.double_clicked() {
        StackRename::start(ui.ctx(), index, &title);
    }
    let clicked = entry.response.clicked().then(|| {
        let click = stack_click(ui.input(|input| input.modifiers));
        LibraryAction::SelectStack(index, click)
    });
    let menu = stack_row::context_menu(&entry.response, index, &title, result, exported);
    menu.or(renamed).or(clicked)
}

/// How the stack at `index` is selected.
fn stack_selection(marks: &LibraryMarks<'_>, index: usize) -> RowSelection {
    match marks.shown {
        Some(Selection::StackFrame { stack, .. }) if stack == index => RowSelection::Shown,
        _ if marks.selected_stacks.contains(index) => RowSelection::Selected,
        _ => RowSelection::NotSelected,
    }
}

/// What a click with `modifiers` held does to the selected stacks, as in Finder.
fn stack_click(modifiers: egui::Modifiers) -> StackClick {
    if modifiers.command {
        StackClick::Toggle
    } else if modifiers.shift {
        StackClick::Range
    } else {
        StackClick::Only
    }
}
