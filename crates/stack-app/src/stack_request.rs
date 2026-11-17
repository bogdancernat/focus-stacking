//! One stack to stack: its frames, and which of them take part.

use stack_core::FocusStack;

use crate::excluded_frames;

/// A stack to stack, with the frames the user left in.
pub struct StackRequest {
    /// Index of the stack in the opened folder.
    pub stack: usize,
    /// All of the stack's frames, in shot order. The result is cached under all of
    /// them, so it is found again whichever frames were left out.
    pub frames: FocusStack,
    /// The frames to stack, by index into `frames`, in shot order.
    pub stacked_frames: Vec<usize>,
}

impl StackRequest {
    /// The frames to stack, as a stack of their own.
    pub fn included(&self) -> FocusStack {
        excluded_frames::subset(&self.frames, &self.stacked_frames)
    }
}
