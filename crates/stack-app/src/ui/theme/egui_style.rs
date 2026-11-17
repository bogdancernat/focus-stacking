//! Installs the theme in egui: its colors, text sizes and spacing for egui's own widgets.

use std::collections::BTreeMap;

use eframe::egui;
use egui::style::{WidgetVisuals, Widgets};
use egui::{Color32, FontFamily, FontId, Stroke, TextStyle, Theme};

use super::{
    ACCENT, BODY_SIZE, BUTTON_PADDING, CANVAS, CORNER_RADIUS, ERROR, HEADING_SIZE, ITEM_SPACING,
    MONOSPACE_SIZE, PANEL, SEPARATOR, SMALL_SIZE, TEXT, TEXT_ON_ACCENT, TEXT_STRONG, TEXT_WEAK,
    TOOLBAR, WARNING, WIDGET, WIDGET_ACTIVE, WIDGET_HOVERED, WIDGET_OUTLINE,
};
use crate::ui::fonts;

/// Installs the fonts and the dark theme. Call once at startup.
pub fn apply(ctx: &egui::Context) {
    fonts::install(ctx);

    // The MVP has no light theme, so ignore the system appearance.
    ctx.set_theme(Theme::Dark);
    ctx.style_mut_of(Theme::Dark, |style| {
        style.visuals = visuals();
        style.text_styles = text_styles();
        style.spacing.item_spacing = ITEM_SPACING;
        style.spacing.button_padding = BUTTON_PADDING;
    });
}

fn visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = PANEL;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = CANVAS;
    visuals.faint_bg_color = TOOLBAR;
    visuals.weak_text_color = Some(TEXT_WEAK);
    visuals.hyperlink_color = ACCENT;
    visuals.warn_fg_color = WARNING;
    visuals.error_fg_color = ERROR;
    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = Stroke::new(1.0, TEXT_ON_ACCENT);
    visuals.slider_trailing_fill = true;
    style_widgets(&mut visuals.widgets);
    visuals
}

fn style_widgets(widgets: &mut Widgets) {
    // Non-interactive "widgets" are labels and separators.
    style_state(
        &mut widgets.noninteractive,
        PANEL,
        Stroke::new(1.0, SEPARATOR),
        TEXT,
    );
    style_state(&mut widgets.inactive, WIDGET, Stroke::NONE, TEXT);
    let outline = Stroke::new(1.0, WIDGET_OUTLINE);
    style_state(&mut widgets.hovered, WIDGET_HOVERED, outline, TEXT_STRONG);
    style_state(&mut widgets.active, WIDGET_ACTIVE, outline, TEXT_STRONG);
    style_state(&mut widgets.open, WIDGET_ACTIVE, outline, TEXT_STRONG);
}

fn style_state(state: &mut WidgetVisuals, fill: Color32, outline: Stroke, text: Color32) {
    state.bg_fill = fill;
    state.weak_bg_fill = fill;
    state.bg_stroke = outline;
    state.fg_stroke = Stroke::new(1.0, text);
    state.corner_radius = CORNER_RADIUS;
}

fn text_styles() -> BTreeMap<TextStyle, FontId> {
    let text = |size| FontId::new(size, FontFamily::Proportional);
    BTreeMap::from([
        (TextStyle::Small, text(SMALL_SIZE)),
        (TextStyle::Body, text(BODY_SIZE)),
        (TextStyle::Button, text(BODY_SIZE)),
        (
            TextStyle::Heading,
            FontId::new(HEADING_SIZE, fonts::semibold()),
        ),
        (
            TextStyle::Monospace,
            FontId::new(MONOSPACE_SIZE, FontFamily::Monospace),
        ),
    ])
}
