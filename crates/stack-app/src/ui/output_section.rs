//! The inspector's Output section: where Export's dialog starts, and what exported
//! TIFFs are.

use eframe::egui;
use egui::{Button, Label, RichText, Sense, Vec2};

use crate::display_text::display_path;
use crate::output_settings::{OutputSettings, SaveTo};
use crate::ui::headings;
use crate::ui::segmented::{self, Segment, SegmentState};
use crate::ui::theme;
use crate::ui::widgets;

/// The Save To choices, in order, each with its label and tooltip.
const SAVE_TO_CHOICES: [(SaveTo, &str, &str); 2] = [
    (
        SaveTo::StackedFolder,
        "Stacked folder",
        "Export's dialog starts in a Stacked folder next to the stack's RAW files.",
    ),
    (
        SaveTo::Custom,
        "Custom",
        "Export's dialog starts in one folder you choose, for every stack.",
    ),
];

/// What exported files are, on one line.
const FORMAT_TEXT: &str = "16-bit TIFF · sRGB · Lossless";

/// Space between the Save To control and the lines under it.
const LINE_GAP: f32 = 4.0;

/// What the user asked for in the Output section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputAction {
    /// Pick the folder Custom saves in, then choose Custom.
    ChooseFolder,
}

/// Shows the section, editing `output` in place. Picking Custom before a folder was
/// chosen asks for one instead. Returns what the user asked for, if anything.
pub fn show(ui: &mut egui::Ui, output: &mut OutputSettings) -> Option<OutputAction> {
    headings::section(ui, "Output");
    let text_weak = theme::palette(ui.ctx()).text_weak;
    ui.label(RichText::new("Save to").color(text_weak));
    let mut action = save_to_switch(ui, output);
    ui.add_space(LINE_GAP);
    if output.save_to == SaveTo::Custom
        && let Some(folder) = &output.custom_folder
    {
        let path = display_path(folder);
        let chosen = widgets::labeled_row(ui, "Folder", |ui| {
            let clicked = ui.add(Button::new("Choose…").small()).clicked();
            ui.add(Label::new(path.as_str()).truncate())
                .on_hover_text(folder.display().to_string());
            clicked
        });
        if chosen {
            action = Some(OutputAction::ChooseFolder);
        }
    }
    widgets::labeled_value(ui, "Format", RichText::new(FORMAT_TEXT).color(text_weak));
    action
}

/// A segmented control with one segment per Save To choice.
fn save_to_switch(ui: &mut egui::Ui, output: &mut OutputSettings) -> Option<OutputAction> {
    let segments = SAVE_TO_CHOICES.map(|(save_to, label, hint)| Segment {
        glyph: None,
        label,
        hint,
        state: if output.save_to == save_to {
            SegmentState::Chosen
        } else {
            SegmentState::Available
        },
    });
    let size = Vec2::new(ui.available_width(), segmented::HEIGHT);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let index = segmented::show_at(ui, rect, "save_to", &segments)?;
    let (picked, _, _) = SAVE_TO_CHOICES.get(index)?;
    match (picked, &output.custom_folder) {
        (SaveTo::Custom, None) => Some(OutputAction::ChooseFolder),
        _ => {
            output.save_to = *picked;
            None
        }
    }
}
