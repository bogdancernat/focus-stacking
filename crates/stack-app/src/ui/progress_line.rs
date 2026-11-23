//! Stacking progress as a thin accent line, with what is happening as text above it,
//! for the inspector's footer.

use eframe::egui;
use egui::{Rect, Sense, Vec2};
use stack_core::{Progress, Stage};

use crate::stack_queue::QueuePosition;
use crate::ui::theme;

/// Thickness of the line: thin, so it reads as a quiet indicator, not a control.
pub const LINE_HEIGHT: f32 = 4.0;

/// What a stack's run is doing, such as "Baking 12/20", after its place in the
/// batch, if any, such as "Stack 3 of 7 · Baking 12/20".
pub fn label(progress: Option<Progress>, queue: Option<QueuePosition>) -> String {
    let stage = match progress {
        Some(progress) => stage_label(progress),
        None => "Starting…".to_owned(),
    };
    match queue {
        Some(queue) => format!("{queue} · {stage}"),
        None => stage,
    }
}

/// The stage and its count, with aligning and stacking named after the bakery's
/// steps: frames proof, then bake into one. The logs and `stack-cli` keep the plain
/// names, which say exactly what runs.
fn stage_label(progress: Progress) -> String {
    let stage = match progress.stage {
        Stage::Aligning => "Proofing".to_owned(),
        Stage::Stacking => "Baking".to_owned(),
        other => other.to_string(),
    };
    format!("{stage} {}/{}", progress.completed, progress.total)
}

/// How far along the run is, from 0 to 1.
pub fn fraction(progress: Option<Progress>) -> f32 {
    progress.map_or(0.0, |progress| progress.fraction())
}

/// "60%".
pub fn percent(progress: Option<Progress>) -> String {
    format!("{:.0}%", fraction(progress) * 100.0)
}

/// A line `width` points long, filled with the accent up to `fraction`.
pub fn show(ui: &mut egui::Ui, fraction: f32, width: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, LINE_HEIGHT), Sense::hover());
    let radius = LINE_HEIGHT / 2.0;
    let palette = theme::palette(ui.ctx());
    let painter = ui.painter();
    painter.rect_filled(rect, radius, palette.bar_track);
    let filled_width = rect.width() * fraction.clamp(0.0, 1.0);
    // Below the line's height, a rounded fill would bulge out of the track.
    if filled_width >= LINE_HEIGHT {
        let filled = Rect::from_min_size(rect.min, Vec2::new(filled_width, LINE_HEIGHT));
        painter.rect_filled(filled, radius, palette.accent);
    }
}
