//! The appearance menu in the viewer toolbar: follow macOS, or always light or dark.
//!
//! The choice goes straight into egui, which switches the look at once. eframe saves
//! it with the rest of egui's memory, so it is remembered across runs.

use eframe::egui;
use egui::containers::menu::{MenuButton, MenuConfig};
use egui::{Button, ThemePreference};
use egui_phosphor::regular as icons;

use crate::ui::theme;
use crate::ui::widgets;

/// The menu's choices, in order.
const CHOICES: [ThemePreference; 3] = [
    ThemePreference::System,
    ThemePreference::Light,
    ThemePreference::Dark,
];

/// Shows a button with the current choice's icon, opening a menu of all three.
pub fn show(ui: &mut egui::Ui) {
    let current = ui.ctx().options(|options| options.theme_preference);
    let button = widgets::toolbar_button(widgets::icon(glyph(current)));
    let config = MenuConfig::new().style(theme::menu_style);
    let menu = MenuButton::from_button(button).config(config);
    let (response, _) = menu.ui(ui, |ui| {
        for choice in CHOICES {
            let item = Button::selectable(
                choice == current,
                (widgets::icon(glyph(choice)), label(choice)),
            );
            if ui.add(item).clicked() {
                tracing::info!("Appearance set to {}", label(choice));
                ui.ctx().set_theme(choice);
                ui.close();
            }
        }
    });
    response.on_hover_text(format!("Appearance: {}", label(current)));
}

fn glyph(choice: ThemePreference) -> &'static str {
    match choice {
        ThemePreference::System => icons::CIRCLE_HALF,
        ThemePreference::Light => icons::SUN,
        ThemePreference::Dark => icons::MOON,
    }
}

fn label(choice: ThemePreference) -> &'static str {
    match choice {
        ThemePreference::System => "System",
        ThemePreference::Light => "Light",
        ThemePreference::Dark => "Dark",
    }
}
