//! The inspector's Result section for one stack: whether it is stacked, where its
//! result is saved, and what it was made with.

use std::path::PathBuf;

use eframe::egui;
use egui::{Button, Label, RichText, WidgetText};
use egui_phosphor::regular as icons;
use stack_core::{Alignment, ImageSize, StackSettings};

use crate::display_text::{display_name, frames_text};
use crate::result_freshness::Freshness;
use crate::ui::stack_settings;
use crate::ui::theme::{self, Palette};
use crate::ui::widgets;

/// What the Saved row says while a result is only in the app's cache, on hover.
const NOT_EXPORTED_HINT: &str = "Only in the app's cache, which drops the oldest results \
    when full. Export to keep it.";

/// How far the selected stack has got towards a result.
#[derive(Debug, Clone, PartialEq)]
pub enum ResultState {
    /// Has no result, neither from this session nor in the cache.
    NotStacked,
    /// Being stacked right now. The Stack button shows how far it has got.
    Stacking,
    /// Stacked from `stacked_count` frames into an image of `size`, with `settings`.
    Stacked {
        size: ImageSize,
        settings: StackSettings,
        stacked_count: usize,
        /// Whether stacking now would use the same settings and frames.
        freshness: Freshness,
        saved: SavedState,
    },
}

/// Whether a stack's result is saved in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavedState {
    /// Only in the app's cache, or its exported file is gone.
    NotExported,
    /// Exported to this file, which holds the result.
    Exported(PathBuf),
    /// Exported to this file before the stack was restacked: it holds an older result.
    Older(PathBuf),
}

/// What the user asked for in the Result section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultRowsAction {
    /// Show the stack's exported file in the Finder.
    ShowInFinder,
}

/// The result's status, where it is saved, its size, and the settings and frames it
/// was made with, which may differ from the current ones. The stack has `frame_count`
/// frames. Returns what the user asked for, if anything.
pub fn show(
    ui: &mut egui::Ui,
    result: &ResultState,
    frame_count: usize,
) -> Option<ResultRowsAction> {
    let palette = theme::palette(ui.ctx());
    let (size, settings, stacked_count, freshness, saved) = match result {
        ResultState::NotStacked => {
            widgets::labeled_value(ui, "Status", weak(palette, "Not stacked yet"));
            return None;
        }
        ResultState::Stacking => {
            widgets::labeled_value(ui, "Status", weak(palette, "Stacking…"));
            return None;
        }
        ResultState::Stacked {
            size,
            settings,
            stacked_count,
            freshness,
            saved,
        } => (size, settings, stacked_count, freshness, saved),
    };
    if let Some(change) = freshness.change() {
        let status = RichText::new(format!("Out of date: {change}")).color(palette.warning);
        widgets::labeled_value(ui, "Status", status);
    }
    let action = saved_row(ui, saved);
    let size = size.to_string();
    let check = widgets::icon_and_text(icons::CHECK_CIRCLE, &size, palette.accent);
    widgets::labeled_value(ui, "Size", check);
    widgets::labeled_value(ui, "Stacked", frames_text(*stacked_count, frame_count));
    let smoothing = stack_settings::smoothing_label(settings.smoothing);
    widgets::labeled_value(ui, "Smoothing", smoothing);
    widgets::labeled_value(ui, "Aligned", alignment_text(settings.alignment));
    action
}

/// Where the result is saved: the file's name with a Show in Finder button, or a
/// warning that it isn't, or that the file is older than the result.
fn saved_row(ui: &mut egui::Ui, saved: &SavedState) -> Option<ResultRowsAction> {
    let palette = theme::palette(ui.ctx());
    let (value, hint): (WidgetText, _) = match saved {
        SavedState::NotExported => {
            let value = RichText::new("Not exported").color(palette.warning);
            widgets::labeled_row(ui, "Saved", |ui| {
                ui.add(Label::new(value).truncate())
                    .on_hover_text(NOT_EXPORTED_HINT);
            });
            return None;
        }
        SavedState::Exported(path) => {
            let name = display_name(path).into_owned();
            (name.into(), path.display().to_string())
        }
        SavedState::Older(path) => {
            let value = RichText::new("Older than the result").color(palette.warning);
            let hint = format!(
                "{} holds an earlier result. Export again to update it.",
                path.display()
            );
            (value.into(), hint)
        }
    };
    widgets::labeled_row(ui, "Saved", |ui| {
        let finder = Button::new(widgets::icon(icons::FOLDER_OPEN))
            .small()
            .frame_when_inactive(false);
        let clicked = ui.add(finder).on_hover_text("Show in Finder").clicked();
        ui.add(Label::new(value).truncate()).on_hover_text(hint);
        clicked.then_some(ResultRowsAction::ShowInFinder)
    })
}

fn alignment_text(alignment: Alignment) -> &'static str {
    match alignment {
        Alignment::Auto => "Yes",
        Alignment::Off => "No",
    }
}

fn weak(palette: &Palette, text: &str) -> WidgetText {
    RichText::new(text).color(palette.text_weak).into()
}
