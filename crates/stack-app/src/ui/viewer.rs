//! Central area: a source frame, the live result while stacking, or the final result.

use eframe::egui;
use egui::Frame;
use egui_phosphor::regular as icons;

use crate::ui::theme;
use crate::ui::viewer_toolbar;
use crate::ui::widgets;

pub fn show(ui: &mut egui::Ui) {
    egui::CentralPanel::default()
        .frame(Frame::new().fill(theme::CANVAS))
        .show(ui, |ui| {
            viewer_toolbar::show(ui);
            widgets::empty_state(
                ui,
                icons::IMAGES,
                "Open a folder of .ORF files to begin",
                "Press Cmd+O, or use Open Folder in the library",
            );
        });
}
