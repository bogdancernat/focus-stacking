//! A footer pinned to the bottom of a side panel, under a hairline, so its buttons
//! stay in reach however far the panel's contents above it are scrolled.

use eframe::egui;
use egui::{Frame, Margin, Stroke};

use crate::ui::theme;

/// Space between the hairline and the footer's contents.
const GAP: i8 = 10;

/// Pins a footer with `height` points of contents to the bottom of `ui`; whatever
/// `ui` shows next fills the space above it. `id_salt` tells footers apart.
/// Returns what `add_contents` returns.
pub fn show<R>(
    ui: &mut egui::Ui,
    id_salt: &str,
    height: f32,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let frame = Frame::NONE.inner_margin(Margin {
        top: GAP,
        ..Margin::ZERO
    });
    let footer = egui::Panel::bottom(id_salt)
        .frame(frame)
        .resizable(false)
        .show_separator_line(false)
        .exact_size(f32::from(GAP) + height)
        .show(ui, add_contents);

    // Edge to edge of the glass, reaching into the panel's padding.
    let padding = f32::from(theme::PANEL_PADDING);
    let width = ui.max_rect().x_range().expand(padding);
    let hairline = Stroke::new(1.0, theme::palette(ui.ctx()).hairline);
    ui.painter()
        .hline(width, footer.response.rect.top(), hairline);
    footer.inner
}
