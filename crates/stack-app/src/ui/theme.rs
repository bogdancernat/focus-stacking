//! The app's look: a dark neutral-gray theme with one accent color.
//!
//! Every color and spacing value the panels use is a named constant here,
//! so the whole look can be tuned in one place.

use std::collections::BTreeMap;

use eframe::egui;
use egui::style::{WidgetVisuals, Widgets};
use egui::{
    Color32, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle, Theme, Vec2,
};

use crate::ui::fonts;

// Grays have equal red, green and blue, so they add no color cast that would
// bias how the user judges an image's color and brightness.

/// Behind the image in the viewer. The darkest surface, so the image stands out.
pub const CANVAS: Color32 = Color32::from_gray(22);
/// Faint backgrounds, a step between the canvas and the panels.
const TOOLBAR: Color32 = Color32::from_gray(30);
/// Menus and windows, and what the glass panels look like over the bare canvas.
const PANEL: Color32 = Color32::from_gray(36);
/// Separator lines inside panels.
const SEPARATOR: Color32 = Color32::from_gray(18);
/// Band behind a section heading: a faint white wash, so the glass shows through.
pub const SECTION_BAND: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 10);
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
/// Dims the thumbnail of a frame left out of stacking. Dark enough to tell at a glance,
/// light enough to still recognise the frame.
pub const EXCLUDED_DIM: Color32 = Color32::from_black_alpha(160);
/// The empty part of a frame's contribution bar under a filmstrip thumbnail.
pub const BAR_TRACK: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 22);
/// Behind a small tag drawn over a thumbnail, so it reads over any image.
pub const TAG_BACKGROUND: Color32 = Color32::from_black_alpha(190);
/// Background of the selected library entry: a dark shade of the accent.
pub const SELECTION_FILL: Color32 = Color32::from_rgb(38, 62, 96);
/// Background of a library entry under the pointer, translucent like [`SECTION_BAND`].
pub const ROW_HOVER_FILL: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 9);
/// Tint of the glass panels over their blurred backdrop. Over the bare canvas it comes
/// out close to [`PANEL`]; over a bright image, some of the image's light shows through.
pub const GLASS_TINT: Color32 = Color32::from_rgba_unmultiplied_const(40, 40, 40, 184);
/// Hairline around each glass panel, catching the light like a glass edge.
pub const GLASS_EDGE: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 18);
/// Soft shadow under each glass panel, lifting it off the canvas.
pub const GLASS_SHADOW: Shadow = Shadow {
    offset: [0, 2],
    blur: 16,
    spread: 0,
    color: Color32::from_black_alpha(45),
};
/// The pill in the gap beside a side panel, shown while hovered to resize the panel.
pub const GRIP: Color32 = Color32::from_rgba_unmultiplied_const(255, 255, 255, 140);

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
/// Icons drawn over a filmstrip thumbnail: big enough to read over the image.
pub const OVERLAY_ICON_SIZE: f32 = 24.0;

/// Gap between neighbouring widgets.
const ITEM_SPACING: Vec2 = Vec2::new(8.0, 6.0);
/// Space between a button's label and its edge.
const BUTTON_PADDING: Vec2 = Vec2::new(10.0, 5.0);
/// Rounding of buttons and other controls.
const CORNER_RADIUS: CornerRadius = CornerRadius::same(4);
/// Space between a panel's edge and its contents.
pub const PANEL_PADDING: i8 = 12;
/// [`PANEL_PADDING`] on every side of a panel.
pub const PANEL_MARGIN: Margin = Margin::same(PANEL_PADDING);
/// Space inside the viewer toolbar: even on all sides, since its buttons carry their own padding.
pub const TOOLBAR_MARGIN: Margin = Margin::same(4);
/// Space inside the status bar, wider at the ends so its text clears the rounded corners.
pub const STATUS_BAR_MARGIN: Margin = Margin::symmetric(10, 4);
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
/// Height of the contribution bar under a filmstrip thumbnail, in points: thin, so the
/// thumbnail keeps nearly all of the strip's height.
pub const CONTRIBUTION_BAR_HEIGHT: f32 = 3.0;
/// Gap between a filmstrip thumbnail and its contribution bar, in points.
pub const CONTRIBUTION_BAR_GAP: f32 = 3.0;
/// Size of the thumbnail beside each library entry.
pub const LIBRARY_THUMBNAIL_SIZE: Vec2 = Vec2::new(48.0, 36.0);
/// Rounding of thumbnail slots and of the highlight behind library entries.
pub const THUMBNAIL_CORNER_RADIUS: CornerRadius = CornerRadius::same(3);
/// Space between a library entry's contents and the edge of its highlight.
pub const ROW_PADDING: f32 = 4.0;
/// Width of the accent outline around the filmstrip frame shown in the viewer.
pub const SELECTION_STROKE_WIDTH: f32 = 2.0;
/// Height of the status bar.
pub const STATUS_BAR_HEIGHT: f32 = 28.0;
/// Space around each floating panel. The panels sit in a window inset by the same
/// amount, so neighbours and the window's edges are all two of these apart.
pub const FLOAT_MARGIN: i8 = 6;
/// Rounding of the floating glass panels.
pub const GLASS_CORNER_RADIUS: CornerRadius = CornerRadius::same(10);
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
