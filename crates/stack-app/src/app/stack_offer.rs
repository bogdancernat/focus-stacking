//! The Stack action the inspector offers for the selection: Stack, Restack, or
//! Stack Selected (N) when several are selected.

use egui_phosphor::regular as icons;

use super::StackerApp;
use crate::excluded_frames::MIN_STACKED_FRAMES;
use crate::result_freshness::Freshness;
use crate::selection::Selection;
use crate::ui::action_row::{Availability, Offer, RowAction};

impl StackerApp {
    /// The Stack action for the selection.
    pub(super) fn stack_offer(&self) -> Offer {
        if self.several_stacks_selected() {
            return self.several_stacks_offer();
        }
        let (glyph, label, hint) = match self.selected_result() {
            Some(_) => (
                icons::ARROW_CLOCKWISE,
                "Restack",
                "Stack the selected stack again, replacing its result",
            ),
            None => (icons::STACK, "Stack", "Stack the selected stack"),
        };
        offer(
            glyph,
            label.to_owned(),
            hint.to_owned(),
            self.stack_availability(),
        )
    }

    /// The Stack action under the pile of several selected stacks, if there is one.
    pub(super) fn pile_offer(&self) -> Option<Offer> {
        if !self.several_stacks_selected() {
            return None;
        }
        let mut offer = self.several_stacks_offer();
        if self.stack_run.is_some() {
            offer.availability =
                Availability::Unavailable("Already stacking: the inspector shows how far it is");
        }
        Some(offer)
    }

    /// The selected stacks Stack stacks: those without an up-to-date result, or all of
    /// them when every one is up to date.
    pub(super) fn stacks_to_stack(&self) -> Vec<usize> {
        let needing = self.stacks_needing_work();
        if needing.is_empty() {
            self.target_stacks()
        } else {
            needing
        }
    }

    /// Stack for several selected stacks: only those that need it, unless all are done.
    fn several_stacks_offer(&self) -> Offer {
        let selected = self.target_stacks().len();
        let needing = self.stacks_needing_work().len();
        let skipped = selected - needing;
        let availability = self.gpu_availability();
        if needing == 0 {
            let label = format!("Restack Selected ({selected})");
            let hint = "Stack the selected stacks again, replacing their results".to_owned();
            return offer(icons::ARROW_CLOCKWISE, label, hint, availability);
        }
        let (label, hint) = match skipped {
            0 => (
                format!("Stack Selected ({needing})"),
                "Stack the selected stacks, one after another".to_owned(),
            ),
            _ => (
                format!("Stack Remaining ({needing})"),
                format!(
                    "Stack the {needing} selected stacks without an up-to-date result, one after \
                    another. The {skipped} up to date are skipped."
                ),
            ),
        };
        offer(icons::STACK, label, hint, availability)
    }

    /// The selected stacks with no result, or an out-of-date one.
    fn stacks_needing_work(&self) -> Vec<usize> {
        self.target_stacks()
            .into_iter()
            .filter(|&stack| self.result_freshness(stack) != Some(Freshness::UpToDate))
            .collect()
    }

    /// Whether the selection can be stacked now, given the GPU and what is selected.
    fn stack_availability(&self) -> Availability {
        if let Availability::Unavailable(reason) = self.gpu_availability() {
            return Availability::Unavailable(reason);
        }
        match self.folder.as_ref().and_then(|folder| folder.selection) {
            Some(Selection::StackFrame { stack, .. }) => self.frames_availability(stack),
            Some(Selection::Single(_)) => {
                Availability::Unavailable("Single images can be previewed, but not stacked")
            }
            None => Availability::Unavailable("Select a stack in the library first"),
        }
    }

    fn gpu_availability(&self) -> Availability {
        match self.gpu {
            Some(_) => Availability::Ready,
            None => Availability::Unavailable("Stacking needs a GPU, and none was found"),
        }
    }

    /// Whether the stack at `stack` has enough frames left in to be stacked.
    fn frames_availability(&self, stack: usize) -> Availability {
        let included = self
            .folder
            .as_ref()
            .and_then(|folder| folder.scanned()?.stack_request(stack))
            .map_or(0, |request| request.stacked_frames.len());
        if included < MIN_STACKED_FRAMES {
            return Availability::Unavailable(
                "At least 2 frames must be included. Right-click a frame in the filmstrip \
                to include it.",
            );
        }
        Availability::Ready
    }
}

fn offer(glyph: &'static str, label: String, hint: String, availability: Availability) -> Offer {
    Offer {
        action: RowAction::Stack,
        glyph,
        label,
        hint,
        availability,
    }
}
