//! A finished stack, kept for viewing and exporting.

use std::sync::Arc;

use stack_core::LinearImage;

use crate::viewer_texture::ViewerTexture;

/// The latest stack that finished, ready to show in the viewer.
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
