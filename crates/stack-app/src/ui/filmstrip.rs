//! Bottom strip: thumbnails of the selected stack's frames, in shot order.
//!
//! Clicking a thumbnail, or pressing <kbd>←</kbd> / <kbd>→</kbd>, picks the frame
//! shown in the viewer.

use eframe::egui;
use egui::{Key, Modifiers, Rect, ScrollArea, Sense, Stroke, StrokeKind, Vec2};
use egui_phosphor::regular as icons;
use stack_core::FocusStack;

use crate::display_text::display_name;
use crate::opened_folder::OpenedFolder;
use crate::thumbnails::Thumbnails;
use crate::ui::glass::{self, Glass};
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::ui::widgets;

/// A move through the stack's frames with the arrow keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Previous,
    Next,
}

impl Step {
    /// The frame index one step away from `frame`, or `None` past either end.
    fn apply(self, frame: usize, frame_count: usize) -> Option<usize> {
        match self {
            Self::Previous => frame.checked_sub(1),
            Self::Next => Some(frame + 1).filter(|&next| next < frame_count),
        }
    }
}

/// Shows the selected stack's frames. Returns the index of a frame the user picked.
pub fn show(ui: &mut egui::Ui, glass: &mut Glass, folder: Option<&OpenedFolder>) -> Option<usize> {
    let panel =
        egui::Panel::bottom("filmstrip").exact_size(glass::outer_size(theme::FILMSTRIP_HEIGHT));
    glass.panel(ui, panel, theme::PANEL_MARGIN, |ui| {
        let selected = folder.and_then(|folder| {
            let (stack, shown_frame) = folder.selected_stack()?;
            Some((stack, shown_frame, &folder.thumbnails))
        });
        let Some((stack, shown_frame, thumbnails)) = selected else {
            no_stack_hint(ui);
            return None;
        };
        let stepped_to =
            pressed_step(ui).and_then(|step| step.apply(shown_frame, stack.frames.len()));
        let clicked = frame_strip(ui, stack, thumbnails, shown_frame, stepped_to);
        clicked.or(stepped_to)
    })
}

fn pressed_step(ui: &egui::Ui) -> Option<Step> {
    ui.input_mut(|input| {
        if input.consume_key(Modifiers::NONE, Key::ArrowLeft) {
            Some(Step::Previous)
        } else if input.consume_key(Modifiers::NONE, Key::ArrowRight) {
            Some(Step::Next)
        } else {
            None
        }
    })
}

/// Draws the thumbnails, outlining the one shown in the viewer. Returns a clicked frame's index.
///
/// `stepped_to` is a frame just picked with the arrow keys: it is outlined and scrolled into view.
fn frame_strip(
    ui: &mut egui::Ui,
    stack: &FocusStack,
    thumbnails: &Thumbnails,
    shown_frame: usize,
    stepped_to: Option<usize>,
) -> Option<usize> {
    let height = ui.available_height();
    let size = Vec2::new(height * theme::THUMBNAIL_ASPECT, height);
    let outlined = stepped_to.unwrap_or(shown_frame);
    let mut clicked = None;
    ScrollArea::horizontal().auto_shrink(false).show(ui, |ui| {
        ui.horizontal(|ui| {
            for (index, frame) in stack.frames.iter().enumerate() {
                let hint = format!("Frame {} · {}", index + 1, display_name(&frame.path));
                let thumbnail = thumbnails.get(&frame.path);
                // Not focusable: a focused widget would also move egui's focus on ← / →.
                let response = thumbnail_view::show(ui, thumbnail, size, Sense::CLICK);
                if index == outlined {
                    outline(ui, response.rect);
                }
                if stepped_to == Some(index) {
                    response.scroll_to_me(None);
                }
                if response.on_hover_text(hint).clicked() {
                    clicked = Some(index);
                }
            }
        });
    });
    clicked
}

fn outline(ui: &egui::Ui, rect: Rect) {
    let stroke = Stroke::new(theme::SELECTION_STROKE_WIDTH, theme::ACCENT);
    let radius = theme::THUMBNAIL_CORNER_RADIUS;
    ui.painter()
        .rect_stroke(rect, radius, stroke, StrokeKind::Inside);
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
