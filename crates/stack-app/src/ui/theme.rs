//! The app's look: a dark neutral-gray theme with one accent color.
//!
//! Every color and spacing value the panels use is a named constant here,
//! so the whole look can be tuned in one place.

use std::collections::BTreeMap;

use eframe::egui;
use egui::style::{WidgetVisuals, Widgets};
use egui::{
    Color32, CornerRadius, FontFamily, FontId, Frame, Margin, Stroke, TextStyle, Theme, Vec2,
};

use crate::ui::fonts;

// Grays have equal red, green and blue, so they add no color cast that would
// bias how the user judges an image's color and brightness.

/// Behind the image in the viewer. The darkest surface, so the image stands out.
pub const CANVAS: Color32 = Color32::from_gray(22);
/// Viewer toolbar and status bar: a step between the canvas and the panels.
pub const TOOLBAR: Color32 = Color32::from_gray(30);
/// Library, inspector and filmstrip backgrounds.
pub const PANEL: Color32 = Color32::from_gray(36);
/// Lines between panels.
pub const SEPARATOR: Color32 = Color32::from_gray(18);
/// Band behind a section heading, a step lighter than [`PANEL`].
pub const SECTION_BAND: Color32 = Color32::from_gray(46);
/// Buttons and other controls at rest.
const WIDGET: Color32 = Color32::from_gray(54);
/// Controls under the mouse pointer.
const WIDGET_HOVERED: Color32 = Color32::from_gray(66);
/// Controls being pressed, and open menus.
const WIDGET_ACTIVE: Color32 = Color32::from_gray(80);
/// Outline of a hovered or pressed control.
const WIDGET_OUTLINE: Color32 = Color32::from_gray(96);

/// Regular text.
pub const TEXT: Color32 = Color32::from_gray(220);
/// Text of a hovered or pressed control.
const TEXT_STRONG: Color32 = Color32::from_gray(245);
/// Secondary text: hints, section headings, captions.
pub const TEXT_WEAK: Color32 = Color32::from_gray(140);
/// Decorative glyphs that should barely show, such as empty-state icons.
pub const TEXT_FAINT: Color32 = Color32::from_gray(75);

/// The single accent: selection, the primary button and progress.
pub const ACCENT: Color32 = Color32::from_rgb(62, 132, 230);
/// Text drawn on top of [`ACCENT`].
pub const TEXT_ON_ACCENT: Color32 = Color32::WHITE;
/// The part of a slider's rail past its thumb. The part before it is [`ACCENT`].
pub const SLIDER_RAIL: Color32 = WIDGET;
/// A slider's thumb: solid and light, so it stands out from the rail.
pub const SLIDER_THUMB: Color32 = Color32::from_gray(235);
/// Warnings, such as a stack that does not start at shot 1.
pub const WARNING: Color32 = Color32::from_rgb(232, 168, 56);
/// Errors in the status bar.
pub const ERROR: Color32 = Color32::from_rgb(232, 92, 80);
/// Dims the window while a folder is dragged over it.
pub const DROP_OVERLAY: Color32 = Color32::from_black_alpha(170);
/// Background of the selected library entry: a dark shade of the accent.
pub const SELECTION_FILL: Color32 = Color32::from_rgb(38, 62, 96);
/// Background of a library entry under the pointer.
pub const ROW_HOVER_FILL: Color32 = Color32::from_gray(44);

/// Body and button text size, in points.
pub const BODY_SIZE: f32 = 13.0;
/// Captions and section headings.
pub const SMALL_SIZE: f32 = 11.0;
/// Panel titles.
const HEADING_SIZE: f32 = 15.0;
/// Monospace text (not used by the panels yet, but egui needs a size).
const MONOSPACE_SIZE: f32 = 12.0;
/// Large decorative icons in empty states.
pub const EMPTY_STATE_ICON_SIZE: f32 = 64.0;
/// Icons next to body text. Phosphor glyphs leave padding inside their em box,
/// so at the text's own size they look too small beside it.
pub const ICON_SIZE: f32 = 16.0;

/// Gap between neighbouring widgets.
const ITEM_SPACING: Vec2 = Vec2::new(8.0, 6.0);
/// Space between a button's label and its edge.
const BUTTON_PADDING: Vec2 = Vec2::new(10.0, 5.0);
/// Rounding of buttons and other controls.
const CORNER_RADIUS: CornerRadius = CornerRadius::same(4);
/// Space between a panel's edge and its contents.
pub const PANEL_PADDING: i8 = 12;
/// Space inside the viewer toolbar and the status bar.
const BAR_MARGIN: Margin = Margin::symmetric(10, 4);
/// Extra space above each section heading in a panel.
pub const SECTION_GAP: f32 = 14.0;
/// Height of the band behind a section heading.
pub const SECTION_BAND_HEIGHT: f32 = 24.0;
/// Space between a section heading and the controls below it.
pub const SECTION_GAP_BELOW: f32 = 6.0;

/// Starting width of the library and inspector panels.
pub const SIDE_PANEL_WIDTH: f32 = 260.0;
/// Narrowest and widest the user can drag the side panels.
pub const SIDE_PANEL_WIDTH_RANGE: std::ops::RangeInclusive<f32> = 200.0..=420.0;
/// Height of the filmstrip, sized for one row of thumbnails.
pub const FILMSTRIP_HEIGHT: f32 = 112.0;
/// Width-to-height ratio of a thumbnail slot: the 4:3 Micro Four Thirds sensor.
pub const THUMBNAIL_ASPECT: f32 = 4.0 / 3.0;
/// Size of the thumbnail beside each library entry.
pub const LIBRARY_THUMBNAIL_SIZE: Vec2 = Vec2::new(48.0, 36.0);
/// Rounding of thumbnail slots and of the highlight behind library entries.
pub const THUMBNAIL_CORNER_RADIUS: CornerRadius = CornerRadius::same(3);
/// Space between a library entry's contents and the edge of its highlight.
pub const ROW_PADDING: f32 = 4.0;
/// Width of the accent outline around the filmstrip frame shown in the viewer.
pub const SELECTION_STROKE_WIDTH: f32 = 2.0;
/// Height of the status bar.
pub const STATUS_BAR_HEIGHT: f32 = 26.0;
/// Height of the inspector's Stack button.
pub const PRIMARY_BUTTON_HEIGHT: f32 = 32.0;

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

/// Frame of the library, inspector and filmstrip.
pub fn panel_frame() -> Frame {
    Frame::new()
        .fill(PANEL)
        .inner_margin(Margin::same(PANEL_PADDING))
}

/// Frame of the viewer toolbar and the status bar.
pub fn bar_frame() -> Frame {
    Frame::new().fill(TOOLBAR).inner_margin(BAR_MARGIN)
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
