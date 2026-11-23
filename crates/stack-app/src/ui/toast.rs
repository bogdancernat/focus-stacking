//! Notices and errors on small glass pills floating at the bottom of the viewer.
//!
//! A notice fades out on its own after a few seconds, unless the pointer is on it.
//! An error stays until dismissed.

use eframe::egui;
use egui::text::LayoutJob;
use egui::{Align2, Area, Button, Color32, Id, Label, Margin, Rect, Vec2};
use egui_phosphor::regular as icons;

use crate::finder::FinderItem;
use crate::notice::{Notice, NoticeLook};
use crate::ui::glass::Glass;
use crate::ui::theme;
use crate::ui::widgets;

/// Space inside a pill, wider at the ends so its text clears the rounded corners.
const PILL_MARGIN: Margin = Margin::symmetric(12, 6);

/// Widest a pill gets, in points, so a long error doesn't run across a wide window.
const MAX_WIDTH: f32 = 560.0;

/// Room kept beside an error's text for the button that dismisses it, in points:
/// an icon plus the button's padding.
const DISMISS_ROOM: f32 = 32.0;

/// Label of a notice's button that shows its files in the Finder.
const FINDER_LABEL: &str = "Show in Finder";

/// Room kept beside a notice's text for its Show in Finder button, in points: an
/// icon, [`FINDER_LABEL`] at the small text size, and the button's padding.
const FINDER_ROOM: f32 = 116.0;

/// What the user asked for in the toast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastAction {
    /// Hide the error.
    DismissError,
    /// Show the notice's files in the Finder.
    ShowInFinder,
    /// Keep showing the notice: the pointer is on it.
    KeepNotice,
}

/// The messages the toast shows.
pub struct Messages<'a> {
    /// The most recent notice, such as a finished or cancelled stack.
    pub notice: Option<&'a Notice>,
    /// The most recent error.
    pub error: Option<&'a str>,
}

/// Shows `messages` centred at the bottom of `viewer`, the notice above the error.
/// A long message is cut short, with the full text on hover.
pub fn show(
    ctx: &egui::Context,
    glass: &mut Glass,
    viewer: Rect,
    messages: &Messages<'_>,
) -> Option<ToastAction> {
    let notice = messages
        .notice
        .and_then(|notice| Some((notice, visible_opacity(ctx, notice)?)));
    if notice.is_none() && messages.error.is_none() {
        return None;
    }
    let gap = f32::from(theme::FLOAT_MARGIN);
    let anchor = viewer.center_bottom() - Vec2::new(0.0, gap);
    let max_width = (viewer.width() - 4.0 * gap).clamp(0.0, MAX_WIDTH);
    Area::new(Id::unique("toast"))
        .movable(false)
        .pivot(Align2::CENTER_BOTTOM)
        .fixed_pos(anchor)
        .show(ctx, |ui| {
            ui.set_max_width(max_width);
            ui.spacing_mut().item_spacing.y = gap;
            let notice_action = notice.and_then(|(notice, opacity)| {
                let pill = ui.scope(|ui| {
                    ui.multiply_opacity(opacity);
                    glass.frame(ui, PILL_MARGIN, |ui| notice_line(ui, notice))
                });
                let hovered = ui.rect_contains_pointer(pill.response.rect);
                pill.inner.or(hovered.then_some(ToastAction::KeepNotice))
            });
            let error_action = messages
                .error
                .and_then(|error| glass.frame(ui, PILL_MARGIN, |ui| error_line(ui, error)));
            notice_action.or(error_action)
        })
        .inner
}

/// The notice's opacity while it shows, keeping the UI repainting so it fades on time.
fn visible_opacity(ctx: &egui::Context, notice: &Notice) -> Option<f32> {
    match notice.look() {
        NoticeLook::Showing { fades_in } => {
            ctx.request_repaint_after(fades_in);
            Some(1.0)
        }
        NoticeLook::Fading { opacity } => {
            ctx.request_repaint();
            Some(opacity)
        }
        NoticeLook::Gone => None,
    }
}

/// The notice, with its Show in Finder button if it has one.
fn notice_line(ui: &mut egui::Ui, notice: &Notice) -> Option<ToastAction> {
    let palette = theme::palette(ui.ctx());
    let text = notice.text();
    let line = icon_and_text(icons::INFO, text, palette.text);
    let Some(item) = notice.finder() else {
        ui.add(Label::new(line).truncate()).on_hover_text(text);
        return None;
    };
    ui.horizontal(|ui| {
        let room = Vec2::new(
            ui.available_width() - FINDER_ROOM,
            ui.spacing().interact_size.y,
        );
        ui.allocate_ui(room, |ui| {
            ui.add(Label::new(line).truncate()).on_hover_text(text);
        });
        let label = icon_and_text(icons::FOLDER_OPEN, FINDER_LABEL, palette.accent);
        let hint = match item {
            FinderItem::File(_) => "Select the file in a Finder window",
            FinderItem::Folder(_) => "Open their folder in a Finder window",
        };
        ui.add(Button::new(label).frame_when_inactive(false))
            .on_hover_text(hint)
            .clicked()
            .then_some(ToastAction::ShowInFinder)
    })
    .inner
}

/// The error, with a button that dismisses it.
fn error_line(ui: &mut egui::Ui, error: &str) -> Option<ToastAction> {
    let error_color = theme::palette(ui.ctx()).error;
    ui.horizontal(|ui| {
        let room = Vec2::new(
            ui.available_width() - DISMISS_ROOM,
            ui.spacing().interact_size.y,
        );
        ui.allocate_ui(room, |ui| {
            let line = icon_and_text(icons::WARNING_CIRCLE, error, error_color);
            ui.add(Label::new(line).truncate()).on_hover_text(error);
        });
        let dismiss = Button::new(widgets::icon(icons::X).color(error_color)).frame(false);
        ui.add(dismiss)
            .on_hover_text("Dismiss")
            .clicked()
            .then_some(ToastAction::DismissError)
    })
    .inner
}

fn icon_and_text(glyph: &str, text: &str, color: Color32) -> LayoutJob {
    widgets::icon_and_text_sized(glyph, text, color, theme::SMALL_SIZE)
}
