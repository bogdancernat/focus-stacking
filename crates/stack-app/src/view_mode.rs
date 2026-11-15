//! What the viewer shows: a source frame, or the stack's result.

/// The viewer's mode, switched in its toolbar or with <kbd>Space</kbd>.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    /// The selected frame of the stack, or the selected single image.
    #[default]
    Frame,
    /// The stacked result: live while stacking, then final.
    Result,
}

impl ViewMode {
    /// The other mode.
    pub fn toggled(self) -> Self {
        match self {
            Self::Frame => Self::Result,
            Self::Result => Self::Frame,
        }
    }
}
