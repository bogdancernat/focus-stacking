//! One stack in the library: its entry, and the menu it opens on a right-click.

use eframe::egui;
use egui::Spinner;
use egui_phosphor::regular as icons;
use stack_core::{FocusStack, ShotNumber};

use crate::display_text::format_clock_time;
use crate::exported_files::ExportedFile;
use crate::stack_result::StackResult;
use crate::thumbnails::Thumbnails;
use crate::ui::library::LibraryAction;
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
    /// The mark on its thumbnail, once it has a result.
    pub badge: Option<ResultBadge>,
    pub activity: StackActivity,
}

/// One stack: its first frame's thumbnail, marked once the stack has a result, its
/// title, and how many frames it has and when it was shot. Hovering the mark says
/// what it means.
pub fn show(
    ui: &mut egui::Ui,
    row: &StackRow<'_>,
    thumbnails: &Thumbnails,
    selection: RowSelection,
) -> RowResponse {
    let stack = row.stack;
    let first_frame = stack.frames.first();
    let thumbnail = first_frame.and_then(|frame| thumbnails.get(&frame.path));
    let subtitle = subtitle(row);
    let text = TwoLineText {
        title: row.title,
        subtitle: &subtitle,
    };
    let leading = Leading::Thumbnail(thumbnail);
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
fn subtitle(row: &StackRow<'_>) -> String {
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
/// `exported` file while it exists, and to remove its `result` if it has one. Returns
/// the action picked from it, if any.
pub fn context_menu(
    response: &egui::Response,
    index: usize,
    title: &str,
    result: Option<&StackResult>,
    exported: Option<&ExportedFile>,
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
        if widgets::trash_menu_button(ui) {
            picked = Some(LibraryAction::DeleteStack(index));
        }
    });
    picked
}
