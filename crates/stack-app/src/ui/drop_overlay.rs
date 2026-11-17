//! A hint over the whole window while files are dragged over it.

use eframe::egui;
use egui::{Align2, Id, LayerId, Order};
use egui_phosphor::regular as icons;

use crate::ui::theme;
use crate::ui::widgets;

/// Dims the window and says what dropping does, while files hover over it.
pub fn show(ctx: &egui::Context) {
    let hovering = ctx.input(|input| !input.raw.hovered_files.is_empty());
    if !hovering {
        return;
    }
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("drop_overlay")));
    let window = ctx.content_rect();
    let text = theme::palette(ctx).text;
    painter.rect_filled(window, 0.0, theme::DROP_OVERLAY);

    let hint = widgets::icon_and_text(
        icons::FOLDER_PLUS,
        "Drop folders to add them to the library",
        text,
    );
    let galley = painter.layout_job(hint);
    let position = Align2::CENTER_CENTER
        .align_size_within_rect(galley.size(), window)
        .min;
    painter.galley(position, galley, text);
}
