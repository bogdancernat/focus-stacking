//! A finished stack, kept for viewing.

use eframe::egui::TextureHandle;

/// The latest stack that finished, ready to show in the viewer.
pub struct StackResult {
    /// Index of the stack in the opened folder.
    pub stack: usize,
    /// The stacked image, uploaded for display.
    pub texture: TextureHandle,
    /// The depth map, uploaded for display.
    pub depth: TextureHandle,
}

/// What the viewer's Result mode can show for the selected stack.
#[derive(Clone, Copy)]
pub enum ResultView<'a> {
    /// The stack is running: its latest live result, once one has arrived.
    Live(Option<&'a TextureHandle>),
    /// The stack finished: its image and its depth map.
    Final {
        image: &'a TextureHandle,
        depth: &'a TextureHandle,
    },
}
