//! The inspector footer's action row: a wide accent button for the next likely step,
//! and a square icon button beside it for the other action, when that one applies.
//!
//! The row is always one button high, so the footer doesn't jump while browsing.

use eframe::egui;
use egui::{Button, Key, KeyboardShortcut, Modifiers, RichText, Vec2};

use crate::ui::theme;
use crate::ui::widgets;

/// Space between the wide button and the icon button, in points.
const GAP: f32 = 6.0;

/// How much dimmer a shortcut is than the label on the accent button.
const SHORTCUT_DIMMING: f32 = 0.7;

/// An action the row can offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowAction {
    /// Stack the selection, or stack it again.
    Stack,
    /// Save the selection's result.
    Export,
}

impl RowAction {
    /// The shortcut that runs the action, wherever it sits in the row.
    fn shortcut(self) -> KeyboardShortcut {
        match self {
            Self::Stack => KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter),
            Self::Export => KeyboardShortcut::new(Modifiers::COMMAND, Key::E),
        }
    }
}

/// Whether an offered action can run now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    Ready,
    /// It can't, for this reason, shown on hover.
    Unavailable(&'static str),
}

/// One action as the row offers it.
pub struct Offer {
    pub action: RowAction,
    /// Phosphor icon, shown before the label, or alone on the icon button.
    pub glyph: &'static str,
    pub label: String,
    /// What the action does, shown on hover.
    pub hint: String,
    pub availability: Availability,
}

/// What the row offers.
pub struct ActionRow {
    /// The next likely step, on the wide accent button.
    pub lead: Offer,
    /// The other action, on the icon button, if it applies.
    pub other: Option<Offer>,
}

/// Shows the row, one button high. Returns the action the user picked, by click or
/// shortcut.
pub fn show(ui: &mut egui::Ui, row: &ActionRow) -> Option<RowAction> {
    let pressed = pressed_shortcut(ui, row);
    let clicked = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            let icon_room = match row.other {
                Some(_) => theme::PRIMARY_BUTTON_HEIGHT + GAP,
                None => 0.0,
            };
            let lead_width = ui.available_width() - icon_room;
            let lead = lead_button(ui, &row.lead, lead_width);
            let other = row.other.as_ref().and_then(|offer| icon_button(ui, offer));
            lead.or(other)
        })
        .inner;
    clicked.or(pressed)
}

/// The action whose shortcut was pressed, if it can run now.
fn pressed_shortcut(ui: &egui::Ui, row: &ActionRow) -> Option<RowAction> {
    let offers = [Some(&row.lead), row.other.as_ref()];
    offers
        .into_iter()
        .flatten()
        .filter(|offer| offer.availability == Availability::Ready)
        .find(|offer| ui.input_mut(|input| input.consume_shortcut(&offer.action.shortcut())))
        .map(|offer| offer.action)
}

/// The wide accent button, with its shortcut. Returns its action when clicked.
fn lead_button(ui: &mut egui::Ui, offer: &Offer, width: f32) -> Option<RowAction> {
    let shortcut = ui.ctx().format_shortcut(&offer.action.shortcut());
    let dimmed = theme::palette(ui.ctx())
        .text_on_accent
        .gamma_multiply(SHORTCUT_DIMMING);
    let button = widgets::primary_button(ui, offer.glyph, &offer.label)
        .shortcut_text(RichText::new(shortcut).color(dimmed))
        .min_size(Vec2::new(width, theme::PRIMARY_BUTTON_HEIGHT));
    add_offered(ui, button, offer, &offer.hint)
}

/// The square gray icon button. Its hover names the action and its shortcut.
fn icon_button(ui: &mut egui::Ui, offer: &Offer) -> Option<RowAction> {
    let shortcut = ui.ctx().format_shortcut(&offer.action.shortcut());
    let hint = format!("{} ({shortcut})\n{}", offer.label, offer.hint);
    let button = Button::new(widgets::icon(offer.glyph))
        .min_size(Vec2::splat(theme::PRIMARY_BUTTON_HEIGHT))
        .corner_radius(theme::ROW_CORNER_RADIUS);
    add_offered(ui, button, offer, &hint)
}

/// Adds `button` for `offer`, enabled only when the offer is ready, with `hint` on hover.
fn add_offered(
    ui: &mut egui::Ui,
    button: Button<'_>,
    offer: &Offer,
    hint: &str,
) -> Option<RowAction> {
    match offer.availability {
        Availability::Ready => ui
            .add(button)
            .on_hover_text(hint)
            .clicked()
            .then_some(offer.action),
        Availability::Unavailable(reason) => {
            ui.add_enabled(false, button).on_disabled_hover_text(reason);
            None
        }
    }
}
