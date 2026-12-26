//! What the viewer shows: the selected stack's result, and switching the viewer's
//! mode from the keyboard.

use eframe::egui;
use egui::{Key, Modifiers};

use super::StackerApp;
use crate::opened_folder::OpenedFolder;
use crate::result_display::ResultDisplay;
use crate::result_view::ResultView;
use crate::selection::Selection;
use crate::stack_result::StackResult;
use crate::view_mode::{ViewMode, ViewerLayout};

impl StackerApp {
    /// What the viewer's Result mode can show for the selected stack, if anything.
    pub(super) fn result_view(&self) -> Option<ResultView<'_>> {
        let stack = self.selected_stack()?;
        if let Some(run) = self.stack_run.as_ref().filter(|run| run.stack == stack) {
            return Some(ResultView::Live(run.live_result()));
        }
        self.selected_result()?;
        let Some(shown) = self.results.shown(stack) else {
            return Some(ResultView::Loading);
        };
        Some(ResultView::Final {
            image: &shown.image,
            depth: &shown.depth,
            retouch: self
                .retouch
                .as_ref()
                .map(|session| session.view(self.brush)),
        })
    }

    /// Keeps the viewer's result in step with the selected stack. Call once per frame.
    pub(super) fn follow_selected_result(&mut self, egui_ctx: &egui::Context) {
        let selected = self.selected_stack();
        let display = self
            .folder
            .as_ref()
            .and_then(|folder| folder.selected_stack())
            .map(|(stack, _)| ResultDisplay::of(stack))
            .unwrap_or_default();
        if let Err(error) = self
            .results
            .follow_selection(selected, &display, &self.cache, egui_ctx)
        {
            self.show_error(&error);
        }
    }

    /// Starts the viewer on the shown stack's result if it has one, else on its frame.
    /// Call when another stack is shown, so it opens on its result, not its first frame.
    pub(super) fn start_view_on_shown_stack(&mut self) {
        self.view = match self.result_view() {
            Some(_) => ViewMode::Result,
            None => ViewMode::Frame,
        };
    }

    /// Starts the viewer as [`Self::start_view_on_shown_stack`] does, if the shown stack
    /// is no longer `shown_before`. The same stack keeps the mode the user picked.
    pub(super) fn start_view_if_stack_changed(&mut self, shown_before: Option<usize>) {
        if self.selected_stack() != shown_before {
            self.start_view_on_shown_stack();
        }
    }

    /// The index of the selected stack, if a stack is selected.
    pub(super) fn selected_stack(&self) -> Option<usize> {
        match self.folder.as_ref()?.selection? {
            Selection::StackFrame { stack, .. } => Some(stack),
            Selection::Single(_) => None,
        }
    }

    /// The stacks the inspector's actions act on: those selected in the library when
    /// there are several, else the shown one.
    pub(super) fn target_stacks(&self) -> Vec<usize> {
        match &self.folder {
            Some(folder) if folder.selected_stacks.is_several() => {
                folder.selected_stacks.iter().collect()
            }
            _ => self.selected_stack().into_iter().collect(),
        }
    }

    /// Whether several stacks are selected in the library, so the actions act on them all.
    pub(super) fn several_stacks_selected(&self) -> bool {
        self.folder
            .as_ref()
            .is_some_and(|folder| folder.selected_stacks.is_several())
    }

    /// Whether several entries are selected, so the viewer shows their pile.
    pub(super) fn shows_pile(&self) -> bool {
        self.folder.as_ref().is_some_and(OpenedFolder::shows_pile)
    }

    /// The selected stack's finished result, if it has one.
    pub(super) fn selected_result(&self) -> Option<&StackResult> {
        self.results.get(self.selected_stack()?)
    }

    /// Switches between Frame and Result on <kbd>Space</kbd>, and to the depth map
    /// and back on <kbd>D</kbd>, when the selected stack has a result. Runs before any
    /// panel, so a focused button never also takes Space as a click.
    pub(super) fn switch_view_on_keys(&mut self, ui: &egui::Ui) {
        // While a stack is being renamed, Space and D are typed into its name. The grid
        // and the pile show no image to switch. While retouching, Space pans.
        if ui.ctx().text_edit_focused()
            || self.layout == ViewerLayout::Grid
            || self.retouch.is_some()
            || self.shows_pile()
        {
            return;
        }
        let result = self.result_view();
        if result.is_none() {
            return;
        }
        let shown = self.view.shown_with(result);
        let (space, d) = ui.input_mut(|input| {
            (
                input.consume_key(Modifiers::NONE, Key::Space),
                input.consume_key(Modifiers::NONE, Key::D),
            )
        });
        if space {
            self.view = shown.after_space();
        } else if d {
            // The depth map exists once stacking finished; until then D does nothing.
            self.view = shown.after_d().shown_with(result);
        }
    }
}
