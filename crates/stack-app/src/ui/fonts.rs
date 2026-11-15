//! Embeds the UI fonts: Geist for text and Phosphor for icons.
//!
//! Geist is one variable font, instanced at three weights.
//!
//! Icons get their own family, [`icons`], instead of being a fallback after
//! the text font: text fonts may have their own glyphs at Phosphor's
//! private-use codepoints, and as a fallback those icons would then render
//! as the text font's glyphs.

use std::sync::Arc;

use eframe::egui;
use egui::epaint::text::VariationCoords;
use egui::{FontData, FontDefinitions, FontFamily, FontTweak};

/// Geist 1.9.2 by Vercel, variable weight.
/// SIL Open Font License: `assets/fonts/Geist-OFL.txt`.
const GEIST: &[u8] = include_bytes!("../../assets/fonts/GeistVariable.ttf");

/// Body text weight. A touch above Regular (400), because egui draws
/// light-on-dark text thinner than macOS does.
const BODY_WEIGHT: f32 = 450.0;
/// Panel titles and the primary button.
const SEMIBOLD_WEIGHT: f32 = 600.0;
/// Section headings.
const BOLD_WEIGHT: f32 = 700.0;

const BODY_KEY: &str = "Geist";
const SEMIBOLD_KEY: &str = "Geist-SemiBold";
const BOLD_KEY: &str = "Geist-Bold";
const ICONS_KEY: &str = "Phosphor";

/// The font family for panel titles and buttons that need emphasis.
pub fn semibold() -> FontFamily {
    FontFamily::Name(SEMIBOLD_KEY.into())
}

/// The font family for section headings.
pub fn bold() -> FontFamily {
    FontFamily::Name(BOLD_KEY.into())
}

/// The font family for Phosphor icons, such as `egui_phosphor::regular::FOLDER_OPEN`.
pub fn icons() -> FontFamily {
    FontFamily::Name(ICONS_KEY.into())
}

/// Registers Geist and Phosphor with egui.
pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    // egui's built-in fonts stay as a fallback for emoji and rare symbols.
    let builtin = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    add_geist(&mut fonts, BODY_KEY, BODY_WEIGHT);
    add_geist(&mut fonts, SEMIBOLD_KEY, SEMIBOLD_WEIGHT);
    add_geist(&mut fonts, BOLD_KEY, BOLD_WEIGHT);
    let phosphor = FontData::from_static(egui_phosphor::Variant::Regular.font_bytes());
    fonts
        .font_data
        .insert(ICONS_KEY.to_owned(), Arc::new(phosphor));

    let text_families = [
        (FontFamily::Proportional, BODY_KEY),
        (semibold(), SEMIBOLD_KEY),
        (bold(), BOLD_KEY),
    ];
    for (family, key) in text_families {
        let fallbacks = family_with_fallbacks(key, &builtin);
        fonts.families.insert(family, fallbacks);
    }
    fonts.families.insert(icons(), vec![ICONS_KEY.to_owned()]);

    ctx.set_fonts(fonts);
}

/// Adds Geist at one weight under `key`.
fn add_geist(fonts: &mut FontDefinitions, key: &str, weight: f32) {
    let tweak = FontTweak {
        coords: VariationCoords::new([(b"wght", weight)]),
        // macOS never hints text. Hinting snaps outlines to the pixel grid,
        // which distorts letter shapes at UI sizes.
        hinting: Some(false),
        ..Default::default()
    };
    let data = FontData::from_static(GEIST).tweak(tweak);
    fonts.font_data.insert(key.to_owned(), Arc::new(data));
}

/// The text font first, then egui's built-in fonts.
fn family_with_fallbacks(text_key: &str, builtin: &[String]) -> Vec<String> {
    std::iter::once(text_key.to_owned())
        .chain(builtin.iter().cloned())
        .collect()
}
