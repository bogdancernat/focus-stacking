//! Right panel: the selection's details, stack settings, output settings and the Stack button.

use std::ops::RangeInclusive;

use eframe::egui;
use egui::{Align, Button, Checkbox, Key, KeyboardShortcut, Layout, Modifiers, Vec2};
use egui_phosphor::regular as icons;
use stack_core::{Alignment, BlendMethod, StackSettings};

use crate::ui::glass::Glass;
use crate::ui::selection_details::{self, Details};
use crate::ui::side_grip::Side;
use crate::ui::slider::Slider;
use crate::ui::stack_controls::{self, StackAction, StackButton};
use crate::ui::theme;
use crate::ui::widgets;

/// The blend methods the inspector offers: each one's button label and tooltip.
const BLEND_METHODS: [(BlendMethod, &str, &str); 2] = [
    (
        BlendMethod::Pyramid,
        "Pyramid",
        "Keeps the sharpest detail at every scale: crisp edges without halos. \
        Best for most stacks.",
    ),
    (
        BlendMethod::WeightedAverage,
        "Weighted",
        "Averages the frames, weighted by sharpness: smoother and lower in noise, \
        but blurred frames show as a soft outline around in-focus edges.",
    ),
];

/// Blur of the sharpness map, in pixels (the Gaussian's sigma). 0 turns it off;
/// past 10, transitions between frames turn soft.
const BLUR_RANGE: RangeInclusive<f32> = 0.0..=10.0;

/// The blur slider snaps to steps this large, in pixels.
const BLUR_STEP: f32 = 0.5;

/// Saves the selected stack's result.
const EXPORT_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::E);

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
        ui.heading("Inspector");
        if let Some(details) = &inspector.details {
            selection_details::show(ui, details);
        }
        let exclude_unused = exclude_unused_button(ui, inspector.unused_frames);
        // The settings of a running stack are fixed.
        let editable = !matches!(inspector.stack, StackButton::Running { .. });
        ui.add_enabled_ui(editable, |ui| stack_settings(ui, settings));
        let export = output_settings(ui, &inspector.export);

        let stack = ui
            .with_layout(Layout::bottom_up(Align::Center), |ui| {
                stack_controls::show(ui, &inspector.stack)
            })
            .inner;
        stack
            .map(InspectorAction::Stack)
            .or(export)
            .or(exclude_unused)
    })
}

/// A button that leaves out the `count` frames the result barely used, if there are any.
fn exclude_unused_button(ui: &mut egui::Ui, count: usize) -> Option<InspectorAction> {
    if count == 0 {
        return None;
    }
    ui.add_space(theme::SECTION_GAP_BELOW);
    let label = format!("Exclude Unused Frames ({count})");
    let size = Vec2::new(ui.available_width(), 0.0);
    let hint = "Leave out the frames marked Unused in the filmstrip: they are the sharpest \
        almost nowhere in the result, so restacking without them is faster. \
        Only a hint: with Pyramid blending, an unused frame can still add some coarse detail.";
    ui.add(Button::new((widgets::icon(icons::BROOM), label)).min_size(size))
        .on_hover_text(hint)
        .clicked()
        .then_some(InspectorAction::ExcludeUnusedFrames)
}

fn stack_settings(ui: &mut egui::Ui, settings: &mut StackSettings) {
    widgets::section_heading(ui, "Stack");

    let mut align = settings.alignment != Alignment::Off;
    let align_hint = "Corrects focus breathing, tripod bumps and handheld movement. \
        The result is cropped to the area every frame covers.";
    if ui
        .add(Checkbox::new(&mut align, "Align frames"))
        .on_hover_text(align_hint)
        .changed()
    {
        settings.alignment = if align {
            Alignment::Auto
        } else {
            Alignment::Off
        };
    }

    blend_method_switch(ui, &mut settings.blend);
    // Pyramid fusion picks detail per band, without the sharpness map the blur smooths.
    if settings.blend != BlendMethod::WeightedAverage {
        return;
    }
    let blur = &mut settings.focus.blur_sigma;
    widgets::labeled_value(ui, "Blur", format!("{blur:.1} px"));
    let blur_hint = "How far sharpness spreads to neighbouring pixels. \
        More gives smoother transitions between frames, less keeps finer detail.";
    if ui
        .add(Slider::new(blur, BLUR_RANGE))
        .on_hover_text(blur_hint)
        .changed()
    {
        *blur = (*blur / BLUR_STEP).round() * BLUR_STEP;
    }
}

/// A label above one button per blend method, sharing the width, the chosen one selected.
fn blend_method_switch(ui: &mut egui::Ui, blend: &mut BlendMethod) {
    ui.label("Method");
    let gap = ui.spacing().item_spacing.x;
    let button_size = Vec2::new((ui.available_width() - gap) / 2.0, 0.0);
    ui.horizontal(|ui| {
        for (method, label, hint) in BLEND_METHODS {
            let button = Button::selectable(*blend == method, label).min_size(button_size);
            if ui.add(button).on_hover_text(hint).clicked() {
                *blend = method;
            }
        }
    });
}

fn output_settings(ui: &mut egui::Ui, button: &ExportButton) -> Option<InspectorAction> {
    widgets::section_heading(ui, "Output");
    ui.label("16-bit TIFF");
    ui.weak("sRGB, lossless compression");
    ui.add_space(theme::SECTION_GAP_BELOW);

    let size = Vec2::new(ui.available_width(), theme::PRIMARY_BUTTON_HEIGHT);
    match button {
        ExportButton::Unavailable(reason) => {
            let button = Button::new((widgets::icon(icons::EXPORT), "Export…")).min_size(size);
            ui.add_enabled(false, button)
                .on_disabled_hover_text(*reason);
            None
        }
        ExportButton::Ready => {
            let shortcut = ui.input_mut(|input| input.consume_shortcut(&EXPORT_SHORTCUT));
            let button = Button::new((widgets::icon(icons::EXPORT), "Export…")).min_size(size);
            let clicked = ui
                .add(button)
                .on_hover_text("Save the result as a 16-bit TIFF (Cmd+E)")
                .clicked();
            (clicked || shortcut).then_some(InspectorAction::Export)
        }
        ExportButton::Saving => {
            let button = Button::new((widgets::icon(icons::EXPORT), "Saving…")).min_size(size);
            ui.add_enabled(false, button);
            None
        }
    }
}
