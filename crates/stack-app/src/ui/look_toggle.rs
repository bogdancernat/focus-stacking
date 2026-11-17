//! The viewer toolbar's look toggle: the camera's look, or the image as it will be
//! exported. Flipped by clicking it or pressing <kbd>\</kbd>.

use eframe::egui;
use egui::{Key, KeyboardShortcut, Modifiers};
use egui_phosphor::regular as icons;

use crate::frame_preview::{PreviewState, RawDecode};
use crate::opened_folder::OpenedFolder;
use crate::stack_result::ResultView;
use crate::ui::theme;
use crate::ui::widgets;
use crate::view_mode::ViewMode;
use crate::viewer_look::ViewerLook;
use crate::viewer_texture::ViewerTexture;

/// <kbd>\</kbd>, Lightroom's before/after key.
const LOOK_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Backslash);

/// Whether the shown image has a camera look to flip to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookSupport {
    Available,
    /// It has none, for this reason, shown on hover.
    Missing(&'static str),
}

/// The toggle's state: the chosen look, and whether the shown image has it.
pub struct LookToggle {
    pub look: ViewerLook,
    pub support: LookSupport,
}

/// Whether the image the viewer shows in mode `shown` has a camera look, or `None` when
/// the toggle has nothing to act on: no image yet, or the depth map.
pub fn support(
    shown: ViewMode,
    result: Option<ResultView<'_>>,
    folder: Option<&OpenedFolder>,
) -> Option<LookSupport> {
    match (shown, result) {
        (ViewMode::Depth, _) => None,
        (
            ViewMode::Result,
            Some(ResultView::Live(Some(image)) | ResultView::Final { image, .. }),
        ) => Some(texture_support(
            &image.texture,
            "No camera look: the camera's JPEG couldn't be matched to this result.",
        )),
        (ViewMode::Result, Some(_)) => None,
        (ViewMode::Frame | ViewMode::Result, _) => frame_support(folder?),
    }
}

/// The shown frame's support: its embedded JPEG stands in until its RAW is decoded.
fn frame_support(folder: &OpenedFolder) -> Option<LookSupport> {
    let (_, state) = folder.preview.shown()?;
    if !matches!(folder.preview.raw_decode(), Some(RawDecode::Done)) {
        return Some(LookSupport::Missing(
            "The camera's JPEG is shown until the RAW is decoded.",
        ));
    }
    match state {
        PreviewState::Ready(texture) => Some(texture_support(
            texture,
            "No camera look: the camera's JPEG in this file couldn't be matched.",
        )),
        PreviewState::Loading | PreviewState::Failed(_) => None,
    }
}

/// Available when `texture` has a camera layer, else missing because `why_missing`.
fn texture_support(texture: &ViewerTexture, why_missing: &'static str) -> LookSupport {
    if texture.has_camera_look() {
        LookSupport::Available
    } else {
        LookSupport::Missing(why_missing)
    }
}

/// Shows the toggle. Returns the other look when the user clicks it or presses
/// <kbd>\</kbd>, except while a stack is being renamed.
pub fn show(ui: &mut egui::Ui, toggle: &LookToggle) -> Option<ViewerLook> {
    let typing = ui.ctx().text_edit_focused();
    let pressed = !typing && ui.input_mut(|input| input.consume_shortcut(&LOOK_SHORTCUT));
    let palette = theme::palette(ui.ctx());
    let (text, color, hint) = match toggle.look {
        ViewerLook::Camera => (
            "Camera Colors",
            palette.accent,
            "Camera Colors: colors and tones matched to the camera's JPEG, for viewing only. \
            The exported TIFF is neutral: switch to As Exported to see it.",
        ),
        ViewerLook::AsExported => (
            "As Exported",
            palette.text_weak,
            "As Exported: the neutral rendering the TIFF is saved with. \
            Switch back to see Camera Colors.",
        ),
    };
    let shortcut = ui.ctx().format_shortcut(&LOOK_SHORTCUT);
    let mut hint = format!("{hint} ({shortcut})");
    if let LookSupport::Missing(reason) = toggle.support {
        hint.push_str("\n\n");
        hint.push_str(reason);
    }
    let label = widgets::icon_and_text_sized(icons::SPARKLE, text, color, theme::SMALL_SIZE);
    let clicked = ui
        .add(widgets::toolbar_button(label))
        .on_hover_text(hint)
        .clicked();
    (clicked || pressed).then(|| toggle.look.toggled())
}
