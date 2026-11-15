//! What the user selected in the library and the filmstrip.

use std::cmp::Ordering;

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

impl Selection {
    /// This selection once the stack at `removed` is gone: stacks after it move up by one.
    ///
    /// `None` if it pointed into the removed stack.
    pub fn after_stack_removed(self, removed: usize) -> Option<Self> {
        match self {
            Self::StackFrame { stack, frame } => {
                let stack = stack_index_after_removal(stack, removed)?;
                Some(Self::StackFrame { stack, frame })
            }
            Self::Single(_) => Some(self),
        }
    }
}

/// Where the stack at `index` ends up once the stack at `removed` is gone.
///
/// `None` if it is the removed stack itself.
pub fn stack_index_after_removal(index: usize, removed: usize) -> Option<usize> {
    match index.cmp(&removed) {
        Ordering::Less => Some(index),
        Ordering::Equal => None,
        Ordering::Greater => Some(index - 1),
    }
}
