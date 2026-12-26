//! What the viewer shows while a result is retouched.

use eframe::egui::TextureId;

use crate::brush_settings::BrushSettings;
use crate::retouch_overlays::FocusHighlight;
use crate::viewer_texture::ViewerTexture;

/// Whether the viewer shows the retouched result or the frame to copy from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Peek {
    #[default]
    Result,
    /// The source frame in place of the result, while its key is held.
    Source,
}

/// Whether there is a stroke to undo, or to redo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    Available,
    Nothing,
}

/// Which way to step through the strokes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryStep {
    Undo,
    Redo,
}

/// What the viewer shows of a retouching session.
#[derive(Clone, Copy)]
pub struct RetouchView<'a> {
    /// The number of the frame to copy from, counted from 1 as in the filmstrip.
    pub source_number: Option<usize>,
    /// The frame to copy from, once it has loaded.
    pub source: Option<&'a ViewerTexture>,
    pub peek: Peek,
    pub settings: BrushSettings,
    /// The strokes that can be undone and redone.
    pub undo: StepState,
    pub redo: StepState,
    /// Whether anything is retouched that can be reset.
    pub reset: StepState,
    /// Where the source frame is in focus, while that shows.
    pub areas: Option<TextureId>,
    /// Whether that is asked for.
    pub highlight: FocusHighlight,
    /// The outline of what is retouched, while erasing.
    pub retouched: Option<TextureId>,
}
