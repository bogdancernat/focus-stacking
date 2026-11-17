//! How a stack's result is displayed: turned upright as the camera was held, and
//! matched to the tones of the camera's own JPEG.

use std::path::PathBuf;

use stack_core::{FocusStack, Orientation};

/// What displaying a stack's result needs from its frames.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResultDisplay {
    /// How the camera was held for the stack.
    pub orientation: Orientation,
    /// The frame whose embedded JPEG the result's camera look is matched to: the
    /// stack's reference frame, which shows the same scene.
    pub reference_frame: Option<PathBuf>,
}

impl ResultDisplay {
    /// What displaying the result of `stack` needs.
    pub fn of(stack: &FocusStack) -> Self {
        Self {
            orientation: stack.orientation(),
            // A path, cloned once per result shown.
            reference_frame: stack.reference_frame().map(|frame| frame.path.clone()),
        }
    }
}
