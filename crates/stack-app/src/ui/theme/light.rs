//! The light theme: white/silver glass over an off-white sheet of graph paper.

use eframe::egui::{Color32, Shadow};

use super::palette::{GridLines, Palette};

/// Crust gold of [`LIGHT`]'s accent: the dark theme's, browned so it holds its own
/// against white glass (contrast 4.7:1) and white text on it reaches 5:1.
const CRUST_GOLD: [u8; 3] = [156, 98, 20];

// As in the dark theme, grays have equal red, green and blue, so they add no color
// cast. Washes are translucent black instead of white, darkening the white glass.

/// The light theme's colors.
pub const LIGHT: Palette = {
    let [r, g, b] = CRUST_GOLD;
    Palette {
        // A step below the white glass, so the panels stand off the sheet.
        canvas: Color32::from_gray(238),
        canvas_grid: GridLines {
            fine: Color32::from_gray(226),
            major: Color32::from_gray(208),
        },
        toolbar: Color32::from_gray(232),
        panel: Color32::from_gray(248),
        separator: Color32::from_gray(218),
        hairline: Color32::from_black_alpha(22),
        widget: Color32::from_gray(226),
        widget_hovered: Color32::from_gray(214),
        widget_active: Color32::from_gray(200),
        widget_outline: Color32::from_gray(160),

        // Text contrast on the glass: 14:1 for regular text, 5:1 for weak text.
        text: Color32::from_gray(36),
        text_strong: Color32::from_gray(12),
        text_weak: Color32::from_gray(108),
        text_faint: Color32::from_gray(184),

        accent: Color32::from_rgb(r, g, b),
        text_on_accent: Color32::WHITE,
        slider_rail: Color32::from_gray(206),
        slider_thumb: Color32::WHITE,
        // Deeper than the dark theme's orange and red, which wash out on white.
        // The orange stays apart from the brown-gold accent (hues 34° and 23°).
        warning: Color32::from_rgb(190, 72, 0),
        error: Color32::from_rgb(200, 48, 40),

        bar_track: Color32::from_black_alpha(20),
        // Fainter than the dark theme's: the same wash reads stronger on white.
        selection_fill: Color32::from_rgba_unmultiplied_const(r, g, b, 64),
        selection_fill_weak: Color32::from_rgba_unmultiplied_const(r, g, b, 30),
        row_hover_fill: Color32::from_black_alpha(10),
        card_fill: Color32::from_black_alpha(8),

        // Over the bare sheet the tint comes out near white; over a dark image, some
        // of the image's shade shows through.
        glass_tint: Color32::from_rgba_unmultiplied_const(252, 252, 252, 200),
        glass_edge: Color32::from_black_alpha(26),
        // Softer but wider than the dark theme's: on a light sheet a strong shadow
        // looks dirty, and the wider blur still lifts the panel.
        glass_shadow: Shadow {
            offset: [0, 4],
            blur: 28,
            spread: 0,
            color: Color32::from_black_alpha(30),
        },
        grip: Color32::from_black_alpha(90),
    }
};
