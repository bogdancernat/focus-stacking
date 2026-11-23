//! A quiet bug icon in the viewer toolbar. Hovering it shows the app version and the
//! GPU that stacks, for bug reports, without spending room on them otherwise.

use eframe::egui;
use egui::Label;
use egui_phosphor::regular as icons;

use crate::ui::theme;
use crate::ui::widgets;

/// Shows the icon, with the version and `gpu_name` on hover.
pub fn show(ui: &mut egui::Ui, gpu_name: &str) {
    let icon = widgets::icon(icons::BUG).color(theme::palette(ui.ctx()).text_weak);
    ui.add(Label::new(icon).selectable(false))
        .on_hover_ui(|ui| about(ui, gpu_name));
}

/// The version and the GPU, one per line.
fn about(ui: &mut egui::Ui, gpu_name: &str) {
    let text_color = theme::palette(ui.ctx()).text;
    let version = format!(
        "{} v{} · baked in Rust",
        stack_core::APP_NAME,
        stack_core::VERSION
    );
    let lines = [
        (icons::INFO, version.as_str()),
        (icons::GRAPHICS_CARD, gpu_name),
    ];
    for (glyph, text) in lines {
        let line = widgets::icon_and_text_sized(glyph, text, text_color, theme::SMALL_SIZE);
        ui.label(line);
    }
}
