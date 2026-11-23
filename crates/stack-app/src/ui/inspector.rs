//! Right panel: the selection's details, stack settings, output settings, and the
//! Stack and Export actions pinned at the bottom.

use eframe::egui;
use egui::{Button, RichText, ScrollArea, Vec2};
use egui_phosphor::regular as icons;
use stack_core::StackSettings;

use crate::output_settings::OutputSettings;
use crate::ui::action_row::{self, ActionRow, RowAction};
use crate::ui::glass::Glass;
use crate::ui::output_section::{self, OutputAction};
use crate::ui::pinned_footer;
use crate::ui::result_rows::ResultRowsAction;
use crate::ui::selection_details::{self, Details};
use crate::ui::side_grip::Side;
use crate::ui::stack_controls::{self, RunningStack};
use crate::ui::stack_settings;
use crate::ui::theme;
use crate::ui::widgets;

/// Space above the Exclude Unused Frames button, apart from the details above it.
const BUTTON_GAP: f32 = 8.0;

/// What the footer pinned at the bottom of the inspector shows.
pub enum Footer {
    /// A stack is running: its progress and the Cancel button.
    Running(RunningStack),
    /// The Stack and Export actions for the selection.
    Actions(ActionRow),
}

/// What the inspector shows besides the settings it edits.
pub struct Inspector {
    pub footer: Footer,
    /// The selected stack or image, if one is selected.
    pub details: Option<Details>,
    /// How many included frames of the selected stack its result barely used.
    pub unused_frames: usize,
}

/// What the user asked for in the inspector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorAction {
    Stack,
    Cancel,
    Export,
    /// Leave out the selected stack's frames that its result barely used.
    ExcludeUnusedFrames,
    /// Show the file the selected stack was exported to in the Finder.
    ShowInFinder,
    /// Pick the folder that Save To's Custom saves in.
    ChooseOutputFolder,
}

/// Shows the panel, editing `settings` in place, and returns what the user asked
/// for with its buttons or their shortcuts.
pub fn show(
    ui: &mut egui::Ui,
    glass: &mut Glass,
    settings: &mut StackSettings,
    output: &mut OutputSettings,
    inspector: &Inspector,
) -> Option<InspectorAction> {
    glass.side_panel(ui, Side::Right, "inspector", |ui| {
        // The footer goes first, so the scrolling sections fill the space left above it.
        let height = match inspector.footer {
            Footer::Running(_) => stack_controls::HEIGHT,
            Footer::Actions(_) => theme::PRIMARY_BUTTON_HEIGHT,
        };
        let footer = pinned_footer::show(ui, "inspector_footer", height, |ui| {
            footer(ui, &inspector.footer)
        });
        let scroll = ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| sections(ui, settings, output, inspector));
        footer.or(scroll.inner)
    })
}

/// The footer's controls. Returns what the user asked for with them.
fn footer(ui: &mut egui::Ui, footer: &Footer) -> Option<InspectorAction> {
    match footer {
        Footer::Running(run) => stack_controls::show(ui, run).then_some(InspectorAction::Cancel),
        Footer::Actions(row) => action_row::show(ui, row).map(|action| match action {
            RowAction::Stack => InspectorAction::Stack,
            RowAction::Export => InspectorAction::Export,
        }),
    }
}

/// The sections above the footer. Returns what the user asked for in them.
fn sections(
    ui: &mut egui::Ui,
    settings: &mut StackSettings,
    output: &mut OutputSettings,
    inspector: &Inspector,
) -> Option<InspectorAction> {
    let details_action = match &inspector.details {
        Some(details) => selection_details::show(ui, details).map(|action| match action {
            ResultRowsAction::ShowInFinder => InspectorAction::ShowInFinder,
        }),
        None => {
            ui.weak("Select a stack or an image to see its details.");
            None
        }
    };
    let exclude_unused = exclude_unused_button(ui, inspector.unused_frames);
    // The settings of a running stack are fixed.
    let editable = !matches!(inspector.footer, Footer::Running(_));
    ui.add_enabled_ui(editable, |ui| stack_settings::show(ui, settings));
    let output_action = output_section::show(ui, output).map(|action| match action {
        OutputAction::ChooseFolder => InspectorAction::ChooseOutputFolder,
    });
    details_action.or(exclude_unused).or(output_action)
}

/// A button that leaves out the `count` frames the result barely used, if there are any.
fn exclude_unused_button(ui: &mut egui::Ui, count: usize) -> Option<InspectorAction> {
    if count == 0 {
        return None;
    }
    ui.add_space(BUTTON_GAP);
    let label = format!("Exclude Unused Frames ({count})");
    let hint = "Leave out the frames marked Unused in the filmstrip: they are the sharpest \
        almost nowhere in the result, so restacking without them is faster. \
        Only a hint: fusion weighs detail differently, so an unused frame can still add some.";
    ui.add(secondary_button(ui, icons::BROOM, &label))
        .on_hover_text(hint)
        .clicked()
        .then_some(InspectorAction::ExcludeUnusedFrames)
}

/// A full-width gray button with an icon, for the inspector's lesser actions.
fn secondary_button(ui: &egui::Ui, glyph: &str, label: &str) -> Button<'static> {
    let size = Vec2::new(ui.available_width(), theme::PRIMARY_BUTTON_HEIGHT);
    Button::new((widgets::icon(glyph), RichText::new(label)))
        .min_size(size)
        .corner_radius(theme::ROW_CORNER_RADIUS)
}
