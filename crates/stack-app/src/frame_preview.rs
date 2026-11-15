//! The full-size embedded preview of the file shown in the viewer, loaded in the background.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Instant;

use eframe::egui;
use egui::TextureHandle;
use stack_core::{CancelToken, PreviewError, PreviewImage};

use crate::display_text::{display_name, error_message};
use crate::thumbnails;

/// A preview decoded on a worker thread, on its way to the UI thread.
struct LoadedPreview {
    path: PathBuf,
    result: Result<PreviewImage, PreviewError>,
}

/// How far along the shown file's preview is.
pub enum PreviewState {
    /// A worker is still decoding it.
    Loading,
    /// Uploaded to the GPU and ready to draw.
    Ready(TextureHandle),
    /// The embedded preview could not be read, for this reason.
    Failed(String),
}

/// The embedded preview of one file at a time: the one shown in the viewer.
///
/// Only that file's texture is kept, since a full-size preview takes tens of megabytes.
/// Showing another file, or dropping this, skips a load that has not started yet.
pub struct FramePreview {
    /// The file shown in the viewer, if any.
    path: Option<PathBuf>,
    state: PreviewState,
    sender: Sender<LoadedPreview>,
    receiver: Receiver<LoadedPreview>,
    /// Cancels the load of `path` when another file is shown.
    cancel: CancelToken,
}

impl FramePreview {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            path: None,
            state: PreviewState::Loading,
            sender,
            receiver,
            cancel: CancelToken::new(),
        }
    }

    /// Starts loading the preview of `path`, unless it is already the one shown.
    pub fn show(&mut self, path: &Path, egui_ctx: &egui::Context) {
        if self.path.as_deref() == Some(path) {
            return;
        }
        self.cancel.cancel();
        self.cancel = CancelToken::new();
        self.path = Some(path.to_owned());
        self.state = PreviewState::Loading;
        self.spawn_load(path.to_owned(), egui_ctx.clone());
    }

    /// Uploads the shown file's preview once it is decoded. Call once per frame.
    pub fn poll(&mut self, egui_ctx: &egui::Context) {
        for loaded in self.receiver.try_iter() {
            // Previews of files shown earlier arrive late when the user scrubs quickly.
            if self.path.as_deref() != Some(loaded.path.as_path()) {
                continue;
            }
            let name = display_name(&loaded.path);
            self.state = match loaded.result {
                Ok(preview) => {
                    tracing::debug!("{name}: preview is {:?}", preview.size());
                    PreviewState::Ready(thumbnails::upload(egui_ctx, &name, &preview))
                }
                Err(error) => {
                    let message = error_message(&error);
                    tracing::warn!("{name}: cannot show preview: {message}");
                    PreviewState::Failed(message)
                }
            };
        }
    }

    /// The file shown in the viewer and how far its preview is, if a file is shown.
    pub fn shown(&self) -> Option<(&Path, &PreviewState)> {
        let path = self.path.as_deref()?;
        Some((path, &self.state))
    }

    fn spawn_load(&self, path: PathBuf, egui_ctx: egui::Context) {
        let sender = self.sender.clone();
        let cancel = self.cancel.clone();
        rayon::spawn(move || {
            if cancel.is_cancelled() {
                return;
            }
            let started = Instant::now();
            let result = stack_core::read_embedded_preview(&path);
            let name = display_name(&path);
            tracing::debug!("{name}: decoded preview in {:.0?}", started.elapsed());
            // A send error means the folder was closed meanwhile, so nobody needs it.
            let _ = sender.send(LoadedPreview { path, result });
            egui_ctx.request_repaint();
        });
    }
}

impl Drop for FramePreview {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}
