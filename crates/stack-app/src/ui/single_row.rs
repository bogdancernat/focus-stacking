//! One single image in the library: its entry, and the menu it opens on a right-click.

use eframe::egui;
use stack_core::Frame;

use crate::display_text::{display_name, format_aperture, format_clock_time, format_exposure};
use crate::thumbnails::Thumbnails;
use crate::ui::library::LibraryAction;
use crate::ui::library_row::{self, Leading, RowSelection};
use crate::ui::two_line_text::TwoLineText;
use crate::ui::widgets;

/// One single image: its thumbnail, its file name, and when and how it was shot.
pub fn show(
    ui: &mut egui::Ui,
    frame: &Frame,
    thumbnails: &Thumbnails,
    selection: RowSelection,
) -> egui::Response {
    let name = display_name(&frame.path);
    let subtitle = subtitle(frame);
    let text = TwoLineText {
        title: &name,
        subtitle: &subtitle,
    };
    let thumbnail = thumbnails.get(&frame.path);
    let leading = Leading::Thumbnail(thumbnail);
    library_row::show(ui, selection, leading, &text, |_| {}).response
}

/// "09:41 · 1/250 s · f/5.6", leaving out what the file doesn't record.
fn subtitle(frame: &Frame) -> String {
    let info = &frame.info;
    let parts = [
        Some(format_clock_time(info.capture_time)),
        info.exposure_time.map(format_exposure),
        info.f_number.map(format_aperture),
    ];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    parts.join(" · ")
}

/// The right-click menu of the single image at `index`. Returns the action picked
/// from it, if any.
pub fn context_menu(response: &egui::Response, index: usize) -> Option<LibraryAction> {
    let mut picked = None;
    widgets::context_menu(response, |ui| {
        if widgets::trash_menu_button(ui) {
            picked = Some(LibraryAction::DeleteSingle(index));
        }
    });
    picked
}
