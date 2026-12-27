//! The right-click menu of a filmstrip frame: leave it out of stacking or put it
//! back, or move it to the Trash.

use eframe::egui;
use egui::Button;
use egui_phosphor::regular as icons;

use crate::excluded_frames::FrameUse;
use crate::ui::filmstrip::{FilmstripAction, Strip};
use crate::ui::theme;
use crate::ui::widgets;

/// The menu of the frame at `index`. On one of several selected frames it acts on them
/// all, and offers both uses if they differ. Returns the action picked from it, if any.
pub fn show(response: &egui::Response, index: usize, strip: &Strip<'_>) -> Option<FilmstripAction> {
    let mut picked = None;
    widgets::context_menu(response, |ui| {
        let targets = strip.selected.targets_of(index);
        let switched = strip.excluded.switched_use(&targets);
        for new_use in [FrameUse::Excluded, FrameUse::Included] {
            let changes_any = targets
                .iter()
                .any(|frame| strip.excluded.frame_use(frame) != new_use);
            if !changes_any {
                continue;
            }
            let (glyph, label) = label(new_use, targets.len());
            let text = theme::palette(ui.ctx()).text;
            let mut button = Button::new(widgets::icon_and_text(glyph, &label, text));
            if new_use == switched {
                button = button.shortcut_text("X");
            }
            if ui.add(button).clicked() {
                picked = Some(FilmstripAction::SetUse(targets.clone(), new_use));
                ui.close();
            }
        }
        ui.separator();
        let label = if targets.is_several() {
            format!("Move {} Frames to Trash…", targets.len())
        } else {
            widgets::MOVE_TO_TRASH.to_owned()
        };
        if widgets::trash_menu_button(ui, &label) {
            picked = Some(FilmstripAction::Delete(targets));
        }
    });
    picked
}

/// The icon and text of the entry that gives `count` frames the use `new_use`.
fn label(new_use: FrameUse, count: usize) -> (&'static str, String) {
    let frames = if count > 1 {
        format!("{count} Frames ")
    } else {
        String::new()
    };
    match new_use {
        FrameUse::Excluded => (icons::PROHIBIT, format!("Exclude {frames}from Stack")),
        FrameUse::Included => (icons::PLUS_CIRCLE, format!("Include {frames}in Stack")),
    }
}
