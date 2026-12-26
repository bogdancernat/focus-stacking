//! Bottom strip: thumbnails of the selected stack's frames, in shot order, then an
//! arrow and its result and depth map once it has them.
//!
//! Clicking a thumbnail, or pressing <kbd>←</kbd> / <kbd>→</kbd>, picks the frame
//! shown in the viewer. Right-clicking one, or pressing <kbd>X</kbd> for the shown
//! frame, leaves it out of stacking or puts it back. Clicking the result or the depth
//! map shows it instead.

use eframe::egui;
use egui::{Button, Key, Modifiers, ScrollArea};
use egui_phosphor::regular as icons;
use stack_core::FocusStack;

use crate::excluded_frames::{ExcludedFrames, FrameUse};
use crate::frame_contributions::Contributions;
use crate::result_view::ResultView;
use crate::thumbnails::Thumbnails;
use crate::ui::frame_thumbnail::{self, FrameMarks};
use crate::ui::glass::{self, Glass};
use crate::ui::result_tiles::{self, TileScroll};
use crate::ui::theme;
use crate::ui::thumbnail_view;
use crate::ui::widgets;
use crate::view_mode::ViewMode;

/// What the filmstrip shows: the selected stack's frames, then its result.
pub struct Strip<'a> {
    pub stack: &'a FocusStack,
    /// Index of the selected frame, outlined while the viewer shows frames.
    pub shown_frame: usize,
    /// What the viewer shows: a frame, the result or the depth map.
    pub shown: ViewMode,
    /// The stack's result, if it has one or is being stacked.
    pub result: Option<ResultView<'a>>,
    /// The stack's frames that are left out of stacking.
    pub excluded: &'a ExcludedFrames,
    /// How much each frame added to the stack's result, once it has one.
    pub contributions: Option<Contributions<'a>>,
    pub thumbnails: &'a Thumbnails,
}

/// What the user asked for in the filmstrip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilmstripAction {
    /// Show the frame at this index in the viewer.
    Show(usize),
    /// Show the stack's result in the viewer.
    ShowResult,
    /// Show the stack's depth map in the viewer.
    ShowDepth,
    /// Leave the frame at this index out of stacking, or put it back.
    ToggleExcluded(usize),
}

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

/// Shows the selected stack's frames, if a stack is selected.
/// Returns what the user asked for, by click, context menu or key.
pub fn show(
    ui: &mut egui::Ui,
    glass: &mut Glass,
    strip: Option<&Strip<'_>>,
) -> Option<FilmstripAction> {
    let panel =
        egui::Panel::bottom("filmstrip").exact_size(glass::outer_size(theme::FILMSTRIP_HEIGHT));
    glass.panel(ui, panel, theme::PANEL_MARGIN, |ui| {
        let Some(strip) = strip else {
            no_stack_hint(ui);
            return None;
        };
        // While a stack is being renamed, its keys are typed into the name.
        let typing = ui.ctx().text_edit_focused();
        let x_pressed = !typing && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::X));
        let toggled = x_pressed.then_some(FilmstripAction::ToggleExcluded(strip.shown_frame));
        let step = if typing { None } else { pressed_step(ui) };
        let stepped_to =
            step.and_then(|step| step.apply(strip.shown_frame, strip.stack.frames.len()));
        let picked = frame_strip(ui, strip, stepped_to);
        picked.or(stepped_to.map(FilmstripAction::Show)).or(toggled)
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

/// Draws the thumbnails, outlining the one shown in the viewer. Returns what the user
/// asked for on one, by click or context menu.
///
/// `stepped_to` is a frame just picked with the arrow keys: it is outlined and scrolled into view.
fn frame_strip(
    ui: &mut egui::Ui,
    strip: &Strip<'_>,
    stepped_to: Option<usize>,
) -> Option<FilmstripAction> {
    let size = frame_thumbnail::slot_size(ui.available_height());
    let max_share = strip
        .contributions
        .map_or(0.0, |contributions| contributions.max_share());
    let scroll = TileScroll::on_switch(ui, strip.stack, strip.shown);
    let outlined = match (stepped_to, strip.shown) {
        (Some(frame), _) => Some(frame),
        (None, ViewMode::Frame) => Some(strip.shown_frame),
        (None, ViewMode::Result | ViewMode::Depth) => None,
    };
    let mut picked = None;
    ScrollArea::horizontal().auto_shrink(false).show(ui, |ui| {
        ui.horizontal(|ui| {
            // The room for the selection ring keeps the thumbnails apart.
            ui.spacing_mut().item_spacing.x = 0.0;
            for (index, frame) in strip.stack.frames.iter().enumerate() {
                let marks = FrameMarks {
                    frame_use: strip.excluded.frame_use(index),
                    contribution: strip
                        .contributions
                        .and_then(|contributions| contributions.of_frame(index)),
                    max_share,
                };
                let thumbnail = strip.thumbnails.get(&frame.path);
                let response = frame_thumbnail::show(ui, thumbnail, size, &marks);
                if outlined == Some(index) {
                    thumbnail_view::outline(ui, frame_thumbnail::image_rect(response.rect));
                }
                if stepped_to == Some(index) {
                    response.scroll_to_me(None);
                }
                if let Some(action) = context_menu(&response, index, marks.frame_use) {
                    picked = Some(action);
                }
                let hint = frame_thumbnail::hint(index, frame, &marks);
                if response.on_hover_text(hint).clicked() {
                    picked = Some(FilmstripAction::Show(index));
                }
            }
            if let Some(result) = strip.result {
                let tiles = result_tiles::show(ui, result, strip.shown, size, scroll);
                picked = picked.or(tiles);
            }
        });
    });
    picked
}

/// The right-click menu of the frame at `index`: exclude it, or include it again.
fn context_menu(
    response: &egui::Response,
    index: usize,
    frame_use: FrameUse,
) -> Option<FilmstripAction> {
    let (glyph, label) = match frame_use {
        FrameUse::Included => (icons::PROHIBIT, "Exclude from Stack"),
        FrameUse::Excluded => (icons::PLUS_CIRCLE, "Include in Stack"),
    };
    let mut picked = None;
    widgets::context_menu(response, |ui| {
        let text = theme::palette(ui.ctx()).text;
        let button = Button::new(widgets::icon_and_text(glyph, label, text)).shortcut_text("X");
        if ui.add(button).clicked() {
            picked = Some(FilmstripAction::ToggleExcluded(index));
            ui.close();
        }
    });
    picked
}

fn no_stack_hint(ui: &mut egui::Ui) {
    let text_weak = theme::palette(ui.ctx()).text_weak;
    ui.centered_and_justified(|ui| {
        ui.label(widgets::icon_and_text(
            icons::FILM_STRIP,
            "Select one stack to see its frames here",
            text_weak,
        ));
    });
}
