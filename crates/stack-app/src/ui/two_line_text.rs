//! A title over a subtitle, each cut to fit on one line, as library entries and the
//! folder card show them.

use std::sync::Arc;

use eframe::egui;
use egui::text::{LayoutJob, TextWrapping};
use egui::{Color32, FontFamily, FontId, Galley, Pos2, Rect, Vec2};

use crate::ui::theme;

/// Space between the title and the subtitle.
const LINE_GAP: f32 = 2.0;

/// A title, and a smaller, dimmer subtitle under it.
pub struct TwoLineText<'a> {
    pub title: &'a str,
    pub subtitle: &'a str,
}

impl TwoLineText<'_> {
    /// Paints the two lines left-aligned in `rect` and centred on it vertically, the
    /// title in `title_font` and `title_color`. Each line is cut short with "…" if
    /// wider than `rect`. Returns the title's line, as wide as `rect`.
    pub fn paint(
        &self,
        ui: &egui::Ui,
        rect: Rect,
        title_font: FontId,
        title_color: Color32,
    ) -> Rect {
        let width = rect.width().max(0.0);
        let small = FontId::new(theme::SMALL_SIZE, FontFamily::Proportional);
        let text_weak = theme::palette(ui.ctx()).text_weak;
        let title = one_line(ui, self.title, title_font, title_color, width);
        let subtitle = one_line(ui, self.subtitle, small, text_weak, width);

        let height = title.size().y + LINE_GAP + subtitle.size().y;
        let title_top = Pos2::new(rect.left(), rect.center().y - height / 2.0);
        let subtitle_top = title_top + Vec2::new(0.0, title.size().y + LINE_GAP);
        let title_line = Rect::from_min_size(title_top, Vec2::new(width, title.size().y));
        let painter = ui.painter();
        painter.galley(title_top, title, title_color);
        painter.galley(subtitle_top, subtitle, text_weak);
        title_line
    }
}

/// `text` laid out on one line, cut short with "…" if wider than `max_width`.
fn one_line(
    ui: &egui::Ui,
    text: &str,
    font_id: FontId,
    color: Color32,
    max_width: f32,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font_id, color);
    job.wrap = TextWrapping::truncate_at_width(max_width);
    ui.painter().layout_job(job)
}
