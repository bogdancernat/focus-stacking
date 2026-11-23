//! The dark theme: neutral grays, standard for photo editors, with one crust-gold
//! accent, over a dark sheet of graph paper.

use eframe::egui::{Color32, Shadow};

use super::palette::{GridLines, Palette};

/// Crust gold of [`DARK`]'s accent, also used for its selection washes. It sits within
/// the golds of the focaccia in the app icon (`assets/icon/render_icon.swift`).
const CRUST_GOLD: [u8; 3] = [226, 164, 66];

// Grays have equal red, green and blue, so they add no color cast that would
// bias how the user judges an image's color and brightness.

/// The dark theme's colors.
pub const DARK: Palette = {
    let widget = Color32::from_gray(54);
    let [r, g, b] = CRUST_GOLD;
    Palette {
        // The darkest surface, so the image stands out.
        canvas: Color32::from_gray(22),
        // Lighter than the canvas by about the lightness steps of the light theme's
        // lines, a little less, so the grid stays behind the image.
        canvas_grid: GridLines {
            fine: Color32::from_gray(28),
            major: Color32::from_gray(38),
        },
        toolbar: Color32::from_gray(30),
        panel: Color32::from_gray(36),
        separator: Color32::from_gray(18),
        // A faint white, so the glass shows through.
        hairline: Color32::from_rgba_unmultiplied_const(255, 255, 255, 22),
        widget,
        widget_hovered: Color32::from_gray(66),
        widget_active: Color32::from_gray(80),
        widget_outline: Color32::from_gray(96),

        text: Color32::from_gray(220),
        text_strong: Color32::from_gray(245),
        text_weak: Color32::from_gray(140),
        text_faint: Color32::from_gray(75),

        // Gold reads clearly on the neutral grays (contrast 7:1 on panels). White text
        // on it would be faint, so text on it is near black (contrast 8:1).
        accent: Color32::from_rgb(r, g, b),
        text_on_accent: Color32::from_gray(24),
        slider_rail: widget,
        slider_thumb: Color32::from_gray(235),
        // Orange, between the gold accent and the red error color, so none of the
        // three is mistaken for another (hues 37°, 21° and 5°).
        warning: Color32::from_rgb(242, 116, 50),
        error: Color32::from_rgb(232, 92, 80),

        bar_track: Color32::from_rgba_unmultiplied_const(255, 255, 255, 22),
        selection_fill: Color32::from_rgba_unmultiplied_const(r, g, b, 80),
        selection_fill_weak: Color32::from_rgba_unmultiplied_const(r, g, b, 38),
        row_hover_fill: Color32::from_rgba_unmultiplied_const(255, 255, 255, 12),
        card_fill: Color32::from_rgba_unmultiplied_const(255, 255, 255, 10),

        // Over the bare canvas the tint comes out close to `panel`; over a bright
        // image, some of the image's light shows through.
        glass_tint: Color32::from_rgba_unmultiplied_const(40, 40, 40, 184),
        glass_edge: Color32::from_rgba_unmultiplied_const(255, 255, 255, 18),
        glass_shadow: Shadow {
            offset: [0, 2],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(45),
        },
        grip: Color32::from_rgba_unmultiplied_const(255, 255, 255, 140),
    }
};
