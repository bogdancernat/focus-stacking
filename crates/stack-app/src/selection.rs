//! What the user selected in the library and the filmstrip.

/// The selected library entry, and with it the file shown in the viewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection {
    /// A focus stack, showing one of its frames.
    StackFrame {
        /// Index into the folder's stacks.
        stack: usize,
        /// Index into that stack's frames, which are in shot order.
        frame: usize,
    },
    /// A single image, by index into the folder's single images.
    Single(usize),
}
