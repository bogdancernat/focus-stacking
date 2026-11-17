//! Installs the theme in egui: its colors, text sizes and spacing for egui's own widgets.

use std::collections::BTreeMap;

use eframe::egui;
use egui::containers::menu;
use egui::style::{WidgetVisuals, Widgets};
use egui::{Color32, FontFamily, FontId, Stroke, Style, TextStyle, Theme};

use super::palette::Palette;
use super::{
    BODY_SIZE, BUTTON_PADDING, CORNER_RADIUS, HEADING_SIZE, ITEM_SPACING, MENU_ITEM_PADDING_X,
    MONOSPACE_SIZE, SMALL_SIZE,
};
use crate::ui::fonts;

/// Installs the fonts and both themes. Call once at startup.
///
/// Which theme shows is left to the user's choice in the toolbar, which eframe restores
/// with egui's memory before startup. On a first run it follows the macOS appearance.
pub fn apply(ctx: &egui::Context) {
    fonts::install(ctx);

    for theme in [Theme::Dark, Theme::Light] {
        ctx.style_mut_of(theme, |style| {
            style.visuals = visuals(theme);
            style.text_styles = text_styles();
            style.spacing.item_spacing = ITEM_SPACING;
            style.spacing.button_padding = BUTTON_PADDING;
        });
    }
}

/// egui's own look for `theme`, recolored with its palette.
fn visuals(theme: Theme) -> egui::Visuals {
    let palette = Palette::of(theme);
    let mut visuals = theme.default_visuals();
    visuals.panel_fill = palette.panel;
    visuals.window_fill = palette.panel;
    visuals.extreme_bg_color = palette.canvas;
    visuals.faint_bg_color = palette.toolbar;
    visuals.weak_text_color = Some(palette.text_weak);
    visuals.hyperlink_color = palette.accent;
    visuals.warn_fg_color = palette.warning;
    visuals.error_fg_color = palette.error;
    visuals.selection.bg_fill = palette.accent;
    visuals.selection.stroke = Stroke::new(1.0, palette.text_on_accent);
    visuals.slider_trailing_fill = true;
    style_widgets(&mut visuals.widgets, palette);
    visuals
}

/// The style of the app's popup menus: egui's own, with more room beside each item,
/// and the item under the pointer lit with a wash of the accent.
pub fn menu_style(style: &mut Style) {
    menu::menu_style(style);
    style.spacing.button_padding.x = MENU_ITEM_PADDING_X;
    let palette = Palette::of(Theme::from_dark_mode(style.visuals.dark_mode));
    let widgets = &mut style.visuals.widgets;
    for state in [&mut widgets.hovered, &mut widgets.active] {
        state.bg_fill = palette.selection_fill;
        state.weak_bg_fill = palette.selection_fill;
    }
}

fn style_widgets(widgets: &mut Widgets, palette: &Palette) {
    // Non-interactive "widgets" are labels and separators.
    let separator = Stroke::new(1.0, palette.separator);
    style_state(
        &mut widgets.noninteractive,
        palette.panel,
        separator,
        palette.text,
    );
    style_state(
        &mut widgets.inactive,
        palette.widget,
        Stroke::NONE,
        palette.text,
    );
    let outline = Stroke::new(1.0, palette.widget_outline);
    let strong = palette.text_strong;
    style_state(
        &mut widgets.hovered,
        palette.widget_hovered,
        outline,
        strong,
    );
    style_state(&mut widgets.active, palette.widget_active, outline, strong);
    style_state(&mut widgets.open, palette.widget_active, outline, strong);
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
