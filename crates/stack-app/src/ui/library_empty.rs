//! The library panel while the library holds no folder: an invitation to add one.

use eframe::egui;
use egui::{Button, RichText, Vec2};
use egui_phosphor::regular as icons;

use crate::ui::fonts;
use crate::ui::theme;
use crate::ui::widgets;

/// How far down the empty panel its hint starts, as a fraction of the free height:
/// a little above the middle, where the eye expects it.
const TOP: f32 = 0.3;
/// Size of the folder icon: smaller than the viewer's, as the panel is narrow.
const ICON_SIZE: f32 = 44.0;
/// Space between the icon, the lines of the hint, and the button.
const GAP: f32 = 12.0;
/// Size of the Add Folder button.
const BUTTON_SIZE: Vec2 = Vec2::new(150.0, 30.0);

/// Shows the invitation, centred in the panel. Returns whether its button was clicked.
pub fn show(ui: &mut egui::Ui) -> bool {
    let palette = theme::palette(ui.ctx());
    ui.add_space(ui.available_height() * TOP);
    ui.vertical_centered(|ui| {
        let icon = RichText::new(icons::FOLDER_SIMPLE_DASHED)
            .family(fonts::icons())
            .size(ICON_SIZE)
            .color(palette.text_faint);
        ui.label(icon);
        ui.add_space(GAP);
        let title = RichText::new("Your library is empty")
            .family(fonts::semibold())
            .color(palette.text);
        ui.label(title);
        let hint = "Drop folders of .ORF files here, or add one. They stay in the library \
            until you remove them.";
        ui.label(RichText::new(hint).small().weak());
        ui.add_space(GAP);
        let glyph = widgets::icon(icons::FOLDER_PLUS).color(palette.text_on_accent);
        let label = RichText::new("Add Folder…").color(palette.text_on_accent);
        let button = Button::new((glyph, label))
            .fill(palette.accent)
            .corner_radius(theme::ROW_CORNER_RADIUS)
            .min_size(BUTTON_SIZE);
        ui.add(button).clicked()
    })
    .inner
}
