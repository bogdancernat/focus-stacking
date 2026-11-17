//! One stack to stack: its frames, and which of them take part.

use std::path::PathBuf;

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
    /// Where to save the result as a TIFF, when stacking a batch.
    pub export: Option<ExportTo>,
}

/// Where a batch saves a stack's result.
pub struct ExportTo {
    pub folder: PathBuf,
    /// The TIFF's name. A number is added if a file of that name exists.
    pub file_name: String,
}

impl StackRequest {
    /// The frames to stack, as a stack of their own.
    pub fn included(&self) -> FocusStack {
        excluded_frames::subset(&self.frames, &self.stacked_frames)
    }
}
