//! The chips under the Stacks heading that show only the stacks waiting for one step.

use eframe::egui;
use egui::{Button, RichText, Vec2};

use crate::stack_filter::StackFilter;
use crate::ui::result_badge::ResultBadge;
use crate::ui::theme;

/// Space between two chips, and between rows of them when they wrap.
const CHIP_SPACING: Vec2 = Vec2::new(4.0, 4.0);

/// One chip per filter, each with how many of the stacks with `badges` it keeps,
/// the `current` one lit and the empty ones dimmed. Returns the filter picked, if
/// another one was.
pub fn show(
    ui: &mut egui::Ui,
    current: StackFilter,
    badges: &[Option<ResultBadge>],
) -> Option<StackFilter> {
    let text_weak = theme::palette(ui.ctx()).text_weak;
    let mut picked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = CHIP_SPACING;
        for filter in StackFilter::ALL {
            let count = filter.count(badges);
            let mut text =
                RichText::new(format!("{} {count}", filter.label())).size(theme::SMALL_SIZE);
            if count == 0 && filter != current {
                text = text.color(text_weak);
            }
            let chip =
                Button::selectable(filter == current, text).corner_radius(theme::ROW_CORNER_RADIUS);
            if ui.add(chip).on_hover_text(filter.hint()).clicked() {
                picked = Some(filter);
            }
        }
    });
    picked.filter(|&filter| filter != current)
}
