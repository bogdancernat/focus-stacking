//! The bar under the viewer's toolbar while a result is retouched: the frame to copy
//! from, and Done.

use eframe::egui;
use egui::{Align, Layout, RichText};
use egui_phosphor::regular as icons;

use crate::retouch_session::RetouchView;
use crate::ui::glass::Glass;
use crate::ui::theme;
use crate::ui::widgets;

/// What the user asked for with the Retouch button or in the bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RetouchAction {
    /// Start retouching the shown result.
    Start,
    /// Stop retouching.
    Done,
}

/// Shows the bar for `retouch`. Returns what the user asked for in it.
pub fn show(
    ui: &mut egui::Ui,
    glass: &mut Glass,
    retouch: &RetouchView<'_>,
) -> Option<RetouchAction> {
    let panel = egui::Panel::top("retouch_bar");
    glass.panel(ui, panel, theme::TOOLBAR_MARGIN, |ui| {
        ui.horizontal(|ui| {
            source(ui, retouch);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let done = ui
                    .add(widgets::toolbar_button("Done"))
                    .on_hover_text("Stop retouching (Esc)");
                done.clicked().then_some(RetouchAction::Done)
            })
            .inner
        })
        .inner
    })
}

/// Which frame is copied from, and how to pick another.
fn source(ui: &mut egui::Ui, retouch: &RetouchView<'_>) {
    let palette = theme::palette(ui.ctx());
    let text = match retouch.source_number {
        Some(number) => format!("From frame {number}"),
        None => "Preparing…".to_owned(),
    };
    ui.label(widgets::icon_and_text(
        icons::STAMP,
        &text,
        palette.text_strong,
    ))
    .on_hover_text(
        "The frame painting copies from.\n\n\
        ← and → step to its neighbours, and clicking a frame in the filmstrip picks it.\n\
        Option-click the image to pick the frame that is sharpest there.\n\
        Hold S to see the frame in place of the result.",
    );
    if retouch.source.is_none() {
        ui.spinner();
    } else {
        let hint = RichText::new("⌥-click: sharpest here · hold S: show it");
        ui.label(hint.small().color(palette.text_weak));
    }
}
