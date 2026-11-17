//! Right panel: the selection's details, stack settings, output settings, and the
//! Stack button pinned at the bottom.

use eframe::egui;
use egui::{Button, Key, KeyboardShortcut, Modifiers, RichText, ScrollArea, Vec2};
use egui_phosphor::regular as icons;
use stack_core::StackSettings;

use crate::ui::glass::Glass;
use crate::ui::headings;
use crate::ui::pinned_footer;
use crate::ui::selection_details::{self, Details};
use crate::ui::side_grip::Side;
use crate::ui::stack_controls::{self, StackAction, StackButton};
use crate::ui::stack_settings;
use crate::ui::theme;
use crate::ui::widgets;

/// Saves the selected stack's result.
const EXPORT_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::E);

/// Space above the Exclude Unused Frames button, apart from the details above it.
const BUTTON_GAP: f32 = 8.0;

/// What the Export button can do right now.
pub enum ExportButton {
    /// There is nothing to export, for this reason, shown as the button's tooltip.
    Unavailable(&'static str),
    /// The selected stack's result can be saved.
    Ready,
    /// A result is being saved.
    Saving,
}

/// What the inspector shows besides the settings it edits.
pub struct Inspector {
    pub stack: StackButton,
    pub export: ExportButton,
    /// The selected stack or image, if one is selected.
    pub details: Option<Details>,
    /// How many included frames of the selected stack its result barely used.
    pub unused_frames: usize,
}

/// What the user asked for in the inspector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorAction {
    Stack(StackAction),
    Export,
    /// Leave out the selected stack's frames that its result barely used.
    ExcludeUnusedFrames,
}

/// Shows the panel, editing `settings` in place, and returns what the user asked
/// for with its buttons or their shortcuts.
pub fn show(
    ui: &mut egui::Ui,
    glass: &mut Glass,
    settings: &mut StackSettings,
    inspector: &Inspector,
) -> Option<InspectorAction> {
    glass.side_panel(ui, Side::Right, "inspector", |ui| {
        headings::title_row(ui, "Inspector", |_| ());
        // The footer goes first, so the scrolling sections fill the space left above it.
        let height = stack_controls::height(&inspector.stack);
        let stack = pinned_footer::show(ui, "inspector_footer", height, |ui| {
            stack_controls::show(ui, &inspector.stack)
        });
        let scroll = ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| sections(ui, settings, inspector));
        stack.map(InspectorAction::Stack).or(scroll.inner)
    })
}

/// The sections above the footer. Returns what the user asked for in them.
fn sections(
    ui: &mut egui::Ui,
    settings: &mut StackSettings,
    inspector: &Inspector,
) -> Option<InspectorAction> {
    match &inspector.details {
        Some(details) => selection_details::show(ui, details),
        None => {
            ui.weak("Select a stack or an image to see its details.");
        }
    }
    let exclude_unused = exclude_unused_button(ui, inspector.unused_frames);
    // The settings of a running stack are fixed.
    let editable = !matches!(inspector.stack, StackButton::Running { .. });
    ui.add_enabled_ui(editable, |ui| stack_settings::show(ui, settings));
    let export = output_settings(ui, &inspector.export);
    export.or(exclude_unused)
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

fn output_settings(ui: &mut egui::Ui, button: &ExportButton) -> Option<InspectorAction> {
    headings::section(ui, "Output");
    widgets::labeled_value(ui, "Format", "16-bit TIFF");
    widgets::labeled_value(ui, "Color", "sRGB");
    widgets::labeled_value(ui, "Compression", "Lossless");
    ui.add_space(BUTTON_GAP);

    let shortcut = ui.ctx().format_shortcut(&EXPORT_SHORTCUT);
    match button {
        ExportButton::Unavailable(reason) => {
            let button = secondary_button(ui, icons::EXPORT, "Export…").shortcut_text(shortcut);
            ui.add_enabled(false, button)
                .on_disabled_hover_text(*reason);
            None
        }
        ExportButton::Ready => {
            let pressed = ui.input_mut(|input| input.consume_shortcut(&EXPORT_SHORTCUT));
            let button = secondary_button(ui, icons::EXPORT, "Export…").shortcut_text(shortcut);
            let clicked = ui
                .add(button)
                .on_hover_text("Save the result as a 16-bit TIFF, named after the stack")
                .clicked();
            (clicked || pressed).then_some(InspectorAction::Export)
        }
        ExportButton::Saving => {
            ui.add_enabled(false, secondary_button(ui, icons::EXPORT, "Saving…"));
            None
        }
    }
}

/// A full-width gray button with an icon, for the inspector's lesser actions.
fn secondary_button(ui: &egui::Ui, glyph: &str, label: &str) -> Button<'static> {
    let size = Vec2::new(ui.available_width(), theme::PRIMARY_BUTTON_HEIGHT);
    Button::new((widgets::icon(glyph), RichText::new(label)))
        .min_size(size)
        .corner_radius(theme::ROW_CORNER_RADIUS)
}
