//! The colors that change between themes, and the lookup for the theme egui shows.

use eframe::egui;
use egui::{Color32, Shadow, Theme};

use super::dark::DARK;
use super::light::LIGHT;

/// Every color a theme paints with, apart from the overlays drawn over the photo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// Behind the image in the viewer: the surface the image stands out from.
    pub canvas: Color32,
    /// Lines ruled on the canvas, making it graph paper. `None` leaves it plain.
    pub canvas_grid: Option<GridLines>,
    /// Faint backgrounds, a step between the canvas and the panels.
    pub toolbar: Color32,
    /// Menus and windows, and what the glass panels look like over the bare canvas.
    pub panel: Color32,
    /// Separator lines inside panels.
    pub separator: Color32,
    /// Hairlines that divide a panel: over a footer, between groups in a bar.
    pub hairline: Color32,
    /// Buttons and other controls at rest.
    pub widget: Color32,
    /// Controls under the mouse pointer.
    pub widget_hovered: Color32,
    /// Controls being pressed, and open menus.
    pub widget_active: Color32,
    /// Outline of a hovered or pressed control.
    pub widget_outline: Color32,

    /// Regular text.
    pub text: Color32,
    /// Text of a hovered or pressed control, and of selected library entries.
    pub text_strong: Color32,
    /// Secondary text: hints, section headings, captions.
    pub text_weak: Color32,
    /// Decorative glyphs that should barely show, such as empty-state icons.
    pub text_faint: Color32,

    /// The single accent: selection, the primary button and progress.
    pub accent: Color32,
    /// Text drawn on top of [`Self::accent`].
    pub text_on_accent: Color32,
    /// The part of a slider's rail past its thumb. The part before it is [`Self::accent`].
    pub slider_rail: Color32,
    /// A slider's thumb: solid, so it stands out from the rail.
    pub slider_thumb: Color32,
    /// Warnings, such as a stack that does not start at shot 1.
    pub warning: Color32,
    /// Errors, such as in the toast.
    pub error: Color32,

    /// The empty part of a frame's contribution bar under a filmstrip thumbnail.
    pub bar_track: Color32,
    /// Background of the library entry the viewer shows, and of the menu item under the
    /// pointer: a wash of [`Self::accent`] that lets the glass show through.
    pub selection_fill: Color32,
    /// Background of the other selected library entries: a fainter wash of
    /// [`Self::accent`], so the entry the viewer shows stands out among them.
    pub selection_fill_weak: Color32,
    /// Background of a library entry or segment under the pointer.
    pub row_hover_fill: Color32,
    /// Background of a card, such as the opened folder's, and of the count beside a
    /// group heading: a step above the glass.
    pub card_fill: Color32,

    /// Tint of the glass panels over their blurred backdrop.
    pub glass_tint: Color32,
    /// Hairline around each glass panel, catching the light like a glass edge.
    pub glass_edge: Color32,
    /// Soft shadow under each glass panel, lifting it off the canvas.
    pub glass_shadow: Shadow,
    /// The pill in the gap beside a side panel, shown while hovered to resize the panel.
    pub grip: Color32,
}

/// The two line colors of the graph-paper canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridLines {
    /// Most lines: faint, so the grid stays in the background.
    pub fine: Color32,
    /// Every [`super::GRID_MAJOR_EVERY`]th line, stronger, as on printed graph paper.
    pub major: Color32,
}

impl Palette {
    /// The palette of `theme`.
    pub fn of(theme: Theme) -> &'static Self {
        match theme {
            Theme::Dark => &DARK,
            Theme::Light => &LIGHT,
        }
    }
}

/// The palette of the theme egui currently shows.
pub fn palette(ctx: &egui::Context) -> &'static Palette {
    Palette::of(ctx.theme())
}
