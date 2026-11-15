//! Finished stacks, kept for viewing and exporting.

use std::mem;
use std::sync::Arc;

use stack_core::LinearImage;

use crate::selection::stack_index_after_removal;
use crate::viewer_texture::ViewerTexture;

/// A stack that finished, ready to show in the viewer.
pub struct StackResult {
    /// Index of the stack in the opened folder.
    pub stack: usize,
    /// The stacked image, uploaded for display.
    pub texture: ViewerTexture,
    /// The depth map, uploaded for display.
    pub depth: ViewerTexture,
    /// The full-size stacked image, shared with an export thread while it saves.
    pub image: Arc<LinearImage>,
    /// The file name the export dialog suggests.
    pub file_name: String,
}

/// The finished results of the opened folder's stacks, at most one per stack.
///
/// Each keeps its full-size image, a few hundred megabytes, until the stack is
/// restacked or moved to the Trash, or another folder is opened.
#[derive(Default)]
pub struct StackResults {
    results: Vec<StackResult>,
}

impl StackResults {
    /// The result of the stack at index `stack`, if it has one.
    pub fn get(&self, stack: usize) -> Option<&StackResult> {
        self.results.iter().find(|result| result.stack == stack)
    }

    /// Keeps `result`, in place of any earlier result of the same stack.
    pub fn insert(&mut self, result: StackResult) {
        self.results.retain(|kept| kept.stack != result.stack);
        self.results.push(result);
        tracing::debug!("Keeping the results of {} stacks", self.results.len());
    }

    /// Drops the result of the stack at `removed`, and moves the indices of the
    /// stacks after it up by one.
    pub fn remove_stack(&mut self, removed: usize) {
        let kept = mem::take(&mut self.results)
            .into_iter()
            .filter_map(|mut result| {
                result.stack = stack_index_after_removal(result.stack, removed)?;
                Some(result)
            });
        self.results = kept.collect();
    }
}

/// What the viewer's Result mode can show for the selected stack.
#[derive(Clone, Copy)]
pub enum ResultView<'a> {
    /// The stack is running: its latest live result, once one has arrived.
    Live(Option<&'a ViewerTexture>),
    /// The stack finished: its image and its depth map.
    Final {
        image: &'a ViewerTexture,
        depth: &'a ViewerTexture,
    },
}
