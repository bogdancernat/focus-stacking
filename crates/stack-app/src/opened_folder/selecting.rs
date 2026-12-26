//! Selecting stacks, frames and single images in the opened folder.

use eframe::egui;
use stack_core::FocusStack;

use super::{FolderContents, OpenedFolder};
use crate::selected_stacks::{SelectedStacks, StackClick};
use crate::selection::Selection;

impl OpenedFolder {
    /// Changes the selected stacks as a click on the stack at `index` asks.
    pub fn click_stack(&mut self, index: usize, click: StackClick, egui_ctx: &egui::Context) {
        match click {
            StackClick::Only => self.select_stack(index, egui_ctx),
            StackClick::Toggle => self.toggle_stack(index, egui_ctx),
            StackClick::Range => self.select_stack_range(index, egui_ctx),
        }
    }

    /// Selects only the stack at `index`, showing its first frame.
    pub fn select_stack(&mut self, index: usize, egui_ctx: &egui::Context) {
        self.selected_stacks = SelectedStacks::only(index);
        self.show_stack(index, egui_ctx);
    }

    /// Selects the stacks at `stacks`, such as every stack the library shows. The
    /// shown stack stays shown if it is one of them; else the first of them is shown.
    pub fn select_stacks(&mut self, stacks: &[usize], egui_ctx: &egui::Context) {
        let Some(&first) = stacks.first() else {
            return;
        };
        if self
            .shown_stack()
            .is_none_or(|shown| !stacks.contains(&shown))
        {
            self.select_stack(first, egui_ctx);
        }
        self.selected_stacks = stacks.iter().copied().collect();
    }

    /// Shows the frame at `frame` of the shown stack.
    pub fn select_frame(&mut self, frame: usize, egui_ctx: &egui::Context) {
        let Some(Selection::StackFrame { stack, .. }) = self.selection else {
            return;
        };
        self.select(Selection::StackFrame { stack, frame }, egui_ctx);
    }

    /// Selects the single image at `index` and shows it.
    pub fn select_single(&mut self, index: usize, egui_ctx: &egui::Context) {
        self.selected_stacks = SelectedStacks::default();
        self.select(Selection::Single(index), egui_ctx);
    }

    /// The shown stack and the index of its frame in the viewer, if a stack is shown.
    pub fn selected_stack(&self) -> Option<(&FocusStack, usize)> {
        let Some(Selection::StackFrame { stack, frame }) = self.selection else {
            return None;
        };
        Some((self.scanned()?.groups.stacks.get(stack)?, frame))
    }

    /// Adds the stack at `index` to the selection and shows it, or takes it out.
    /// The last selected stack stays selected.
    fn toggle_stack(&mut self, index: usize, egui_ctx: &egui::Context) {
        let Some(shown) = self.shown_stack() else {
            self.select_stack(index, egui_ctx);
            return;
        };
        if !self.selected_stacks.contains(index) {
            self.selected_stacks.insert(index);
            self.show_stack(index, egui_ctx);
            return;
        }
        if self.selected_stacks.len() == 1 {
            return;
        }
        self.selected_stacks.remove(index);
        // The viewer keeps showing a selected stack, so it matches the highlight.
        if shown == index
            && let Some(nearest) = self.selected_stacks.nearest(index)
        {
            self.show_stack(nearest, egui_ctx);
        }
    }

    /// Selects every stack from the shown one to the one at `index`. The shown stack
    /// stays, as the start of the next Shift-click's range.
    fn select_stack_range(&mut self, index: usize, egui_ctx: &egui::Context) {
        let Some(shown) = self.shown_stack() else {
            self.select_stack(index, egui_ctx);
            return;
        };
        self.selected_stacks = SelectedStacks::range(shown, index);
    }

    /// Shows the stack at `index` in the viewer and filmstrip, from its first frame,
    /// and starts loading its thumbnails. Leaves the selected stacks as they are.
    fn show_stack(&mut self, index: usize, egui_ctx: &egui::Context) {
        let first_frame = Selection::StackFrame {
            stack: index,
            frame: 0,
        };
        self.show(first_frame, egui_ctx);
    }

    /// Shows `selection` in the viewer, and starts loading the thumbnails of its stack
    /// for the filmstrip. Leaves the selected stacks as they are.
    pub(super) fn show(&mut self, selection: Selection, egui_ctx: &egui::Context) {
        // Matched on the field, not through `scanned()`, so `thumbnails` can be borrowed too.
        if let FolderContents::Scanned(scanned) = &self.contents
            && let Selection::StackFrame { stack, .. } = selection
            && let Some(stack) = scanned.groups.stacks.get(stack)
        {
            let paths = stack.frames.iter().map(|frame| frame.path.as_path());
            self.thumbnails.request(paths, egui_ctx);
        }
        self.select(selection, egui_ctx);
    }

    /// The index of the shown stack, if a stack is shown.
    pub(super) fn shown_stack(&self) -> Option<usize> {
        match self.selection? {
            Selection::StackFrame { stack, .. } => Some(stack),
            Selection::Single(_) => None,
        }
    }

    /// Selects `selection` and starts loading its preview, if it points at a frame.
    fn select(&mut self, selection: Selection, egui_ctx: &egui::Context) {
        let FolderContents::Scanned(scanned) = &self.contents else {
            return;
        };
        let Some(frame) = scanned.frame(selection) else {
            return;
        };
        self.preview
            .show(&frame.path, frame.info.orientation, egui_ctx);
        self.selection = Some(selection);
    }
}
