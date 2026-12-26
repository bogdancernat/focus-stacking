//! One stack in the library: what its entry shows, the entry, and the menu it opens
//! on a right-click. The viewer's grid shows the same as tiles.

use eframe::egui;
use egui::Spinner;
use egui_phosphor::regular as icons;
use stack_core::{FocusStack, ShotNumber};

use crate::display_text::{format_clock_time, stack_title};
use crate::exported_files::ExportedFile;
use crate::scanned_folder::ScannedFolder;
use crate::stack_names::StackNames;
use crate::stack_result::StackResult;
use crate::thumbnails::Thumbnail;
use crate::ui::entry_thumbnails::EntryThumbnails;
use crate::ui::library::LibraryAction;
use crate::ui::library_groups::LibraryMarks;
use crate::ui::library_row::{self, Leading, RowResponse, RowSelection};
use crate::ui::result_badge::{self, ResultBadge};
use crate::ui::stack_rename::StackRename;
use crate::ui::theme;
use crate::ui::two_line_text::TwoLineText;
use crate::ui::widgets;

/// Size of the spinner on the entry of the stack being stacked: as tall as an icon.
const SPINNER_SIZE: f32 = 14.0;

/// Whether a stack is being stacked right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackActivity {
    Idle,
    Stacking,
}

/// What a stack's entry in the library shows.
pub struct StackRow<'a> {
    /// The stack's name, or "Stack 3". Empty while a field over it renames it.
    pub title: &'a str,
    pub stack: &'a FocusStack,
    /// How many of its frames are left in for stacking.
    pub included: usize,
    /// Its result's thumbnail, or its first frame's, or `None` while neither is loaded.
    pub thumbnail: Option<&'a Thumbnail>,
    /// The mark on its thumbnail, once it has a result.
    pub badge: Option<ResultBadge>,
    pub activity: StackActivity,
}

impl<'a> StackRow<'a> {
    /// What the entry of the stack at `index` in `folder` shows, titled `title`, with
    /// its thumbnail from `thumbnails` and its marks from `marks`. `None` if there is no
    /// such stack.
    pub fn of(
        folder: &'a ScannedFolder,
        index: usize,
        title: &'a str,
        thumbnails: &'a EntryThumbnails<'_>,
        marks: &LibraryMarks<'_>,
    ) -> Option<Self> {
        let stack = folder.groups.stacks.get(index)?;
        let frame_count = stack.frames.len();
        let included = folder
            .excluded(index)
            .map_or(frame_count, |excluded| excluded.included_count(frame_count));
        let activity = if marks.stacking == Some(index) {
            StackActivity::Stacking
        } else {
            StackActivity::Idle
        };
        Some(Self {
            title,
            stack,
            included,
            thumbnail: thumbnails.of_stack(stack, folder.key(index)),
            badge: marks.badges.get(index).copied().flatten(),
            activity,
        })
    }
}

/// The title of the stack at `index` in `folder`: the name the user gave it in
/// `names`, or "Stack 3".
pub fn title_of(folder: &ScannedFolder, index: usize, names: &StackNames) -> String {
    let name = folder.key(index).and_then(|key| names.get(key));
    stack_title(index + 1, name)
}

/// One stack: its result's or first frame's thumbnail, marked once it has a result, its
/// title, and how many frames it has and when it was shot. Hovering the mark says
/// what it means.
pub fn show(ui: &mut egui::Ui, row: &StackRow<'_>, selection: RowSelection) -> RowResponse {
    let stack = row.stack;
    let subtitle = subtitle(row);
    let text = TwoLineText {
        title: row.title,
        subtitle: &subtitle,
    };
    let leading = Leading::Thumbnail(row.thumbnail);
    let mut entry = library_row::show(ui, selection, leading, &text, |ui| {
        if row.activity == StackActivity::Stacking {
            let accent = theme::palette(ui.ctx()).accent;
            ui.add(Spinner::new().size(SPINNER_SIZE).color(accent))
                .on_hover_text("Stacking…");
        }
        if let Some(first_shot) = stack.first_shot().filter(|shot| shot.0 > 1) {
            missing_start_badge(ui, first_shot);
        }
    });
    if let Some(badge) = row.badge {
        let badge_rect = result_badge::paint(ui.painter(), entry.leading, badge);
        if ui.rect_contains_pointer(badge_rect) {
            entry.response = entry.response.on_hover_text(badge.hint());
        }
    }
    entry
}

/// "20 frames · 09:41", or "18 of 20 frames · 09:41" with some left out.
pub fn subtitle(row: &StackRow<'_>) -> String {
    let frame_count = row.stack.frames.len();
    let frames = if row.included == frame_count {
        format!("{frame_count} frames")
    } else {
        format!("{} of {frame_count} frames", row.included)
    };
    match row.stack.frames.first() {
        Some(first) => format!("{frames} · {}", format_clock_time(first.info.capture_time)),
        None => frames,
    }
}

/// A warning icon for a stack whose first frames are missing, e.g. deleted on the camera.
fn missing_start_badge(ui: &mut egui::Ui, first_shot: ShotNumber) {
    let hint = format!(
        "Starts at shot {}: earlier frames of this sequence are missing.",
        first_shot.0
    );
    let warning = theme::palette(ui.ctx()).warning;
    ui.label(widgets::icon(icons::WARNING).color(warning))
        .on_hover_text(hint);
}

/// The right-click menu of the stack at `index`, titled `title`, offering to show its
/// `exported` file while it exists, to remove its `result` if it has one, and to delete it along with
/// the other stacks selected in `marks` if it is one of them. Returns
/// the action picked from it, if any.
pub fn context_menu(
    response: &egui::Response,
    index: usize,
    title: &str,
    result: Option<&StackResult>,
    exported: Option<&ExportedFile>,
    marks: &LibraryMarks<'_>,
) -> Option<LibraryAction> {
    let mut picked = None;
    widgets::context_menu(response, |ui| {
        let text = theme::palette(ui.ctx()).text;
        let label = widgets::icon_and_text(icons::PENCIL_SIMPLE, "Rename…", text);
        if ui
            .button(label)
            .on_hover_text("Name the stack. Exported TIFFs are named after it.")
            .clicked()
        {
            StackRename::start(ui.ctx(), index, title);
            ui.close();
        }
        // Looked for only while the menu is open, not on every frame.
        if exported.is_some_and(|file| file.path.is_file()) {
            let label = widgets::icon_and_text(icons::FOLDER_OPEN, "Show in Finder", text);
            if ui
                .button(label)
                .on_hover_text("Select the exported TIFF in a Finder window.")
                .clicked()
            {
                picked = Some(LibraryAction::ShowInFinder(index));
                ui.close();
            }
        }
        if result.is_some() {
            let label = widgets::icon_and_text(icons::ERASER, "Remove Result", text);
            if ui
                .button(label)
                .on_hover_text("Delete the stacked image. The frames stay.")
                .clicked()
            {
                picked = Some(LibraryAction::RemoveResult(index));
                ui.close();
            }
            ui.separator();
        }
        let targets = marks.selected_stacks.targets_of(index);
        let label = if targets.is_several() {
            format!("Move {} Stacks to Trash…", targets.len())
        } else {
            widgets::MOVE_TO_TRASH.to_owned()
        };
        if widgets::trash_menu_button(ui, &label) {
            picked = Some(LibraryAction::DeleteStacks(targets));
        }
    });
    picked
}
