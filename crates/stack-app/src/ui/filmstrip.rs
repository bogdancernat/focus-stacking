//! Bottom strip: thumbnails of the selected stack's frames, in shot order.

use eframe::egui;
use egui::{ScrollArea, Vec2};
use egui_phosphor::regular as icons;
use stack_core::FocusStack;

use crate::display_text::display_name;
use crate::opened_folder::OpenedFolder;
use crate::thumbnails::Thumbnails;
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::ui::widgets;

pub fn show(ui: &mut egui::Ui, folder: Option<&OpenedFolder>) {
    egui::Panel::bottom("filmstrip")
        .exact_size(theme::FILMSTRIP_HEIGHT)
        .frame(theme::panel_frame())
        .show(ui, |ui| {
            let selected = folder.and_then(|folder| {
                let stack = folder.selected_stack()?;
                Some((stack, &folder.thumbnails))
            });
            match selected {
                Some((stack, thumbnails)) => frame_strip(ui, stack, thumbnails),
                None => no_stack_hint(ui),
            }
        });
}

fn frame_strip(ui: &mut egui::Ui, stack: &FocusStack, thumbnails: &Thumbnails) {
    let height = ui.available_height();
    let size = Vec2::new(height * theme::THUMBNAIL_ASPECT, height);
    ScrollArea::horizontal().auto_shrink(false).show(ui, |ui| {
        ui.horizontal(|ui| {
            for (index, frame) in stack.frames.iter().enumerate() {
                let hint = format!("Frame {} · {}", index + 1, display_name(&frame.path));
                thumbnail_view::show(ui, thumbnails.get(&frame.path), size).on_hover_text(hint);
            }
        });
    });
}

fn no_stack_hint(ui: &mut egui::Ui) {
    ui.centered_and_justified(|ui| {
        ui.label(widgets::icon_and_text(
            icons::FILM_STRIP,
            "Select a stack to see its frames here",
            theme::TEXT_WEAK,
        ));
    });
}
