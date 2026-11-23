//! What the viewer shows: a source frame, the stack's result, or its depth map, or
//! the shown folder's stacks side by side.

use crate::stack_result::ResultView;
use crate::tile_size::TileSize;
use crate::viewer_look::ViewerLook;

/// What the viewer is asked to show, and in which look.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewChoice {
    pub mode: ViewMode,
    pub look: ViewerLook,
    pub layout: ViewerLayout,
    /// How big the grid draws its tiles.
    pub tile_size: TileSize,
}

/// Whether the viewer shows one image or the shown folder's stacks side by side,
/// switched in its toolbar or with <kbd>G</kbd>.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewerLayout {
    /// One image, as [`ViewMode`] picks.
    #[default]
    Image,
    /// A grid of the stacks the library's filter keeps, to pick them by their thumbnails.
    Grid,
}

impl ViewerLayout {
    /// The other layout, which <kbd>G</kbd> switches to.
    pub fn toggled(self) -> Self {
        match self {
            Self::Image => Self::Grid,
            Self::Grid => Self::Image,
        }
    }
}

/// The viewer's mode, switched in its toolbar or with <kbd>Space</kbd> and <kbd>D</kbd>.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    /// The selected frame of the stack, or the selected single image.
    #[default]
    Frame,
    /// The stacked result: live while stacking, then final.
    Result,
    /// Which frame was sharpest at each pixel, nearest white. Only once stacking finished.
    Depth,
}

impl ViewMode {
    /// The mode the viewer can show when asked for `self`: itself, or the nearest
    /// mode that `result` offers.
    pub fn shown_with(self, result: Option<ResultView<'_>>) -> Self {
        match (self, result) {
            (_, None) => Self::Frame,
            (Self::Depth, Some(ResultView::Live(_))) => Self::Result,
            (mode, Some(_)) => mode,
        }
    }

    /// The mode <kbd>Space</kbd> switches to: between the frame and the result.
    pub fn after_space(self) -> Self {
        match self {
            Self::Frame => Self::Result,
            Self::Result | Self::Depth => Self::Frame,
        }
    }

    /// The mode <kbd>D</kbd> switches to: between the depth map and the result.
    pub fn after_d(self) -> Self {
        match self {
            Self::Depth => Self::Result,
            Self::Frame | Self::Result => Self::Depth,
        }
    }
}
