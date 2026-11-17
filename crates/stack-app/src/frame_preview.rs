//! The preview of the file shown in the viewer: its embedded JPEG first, then its decoded RAW.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use eframe::egui;
use stack_core::{CancelToken, Orientation};

use crate::display_text::display_name;
use crate::look_previews::LookPreviews;
use crate::preview_source::PreviewSource;
use crate::viewer_texture::ViewerTexture;

/// How long a file must stay shown before its RAW is decoded.
/// Holding an arrow key steps faster than this, so scrubbing through a stack
/// doesn't queue a slow decode for every frame passed.
const RAW_DECODE_DELAY: Duration = Duration::from_millis(300);

/// A preview decoded on a worker thread, on its way to the UI thread.
struct LoadedPreview {
    path: PathBuf,
    source: PreviewSource,
    result: anyhow::Result<LookPreviews>,
}

/// What the viewer can draw for the shown file.
pub enum PreviewState {
    /// Nothing is decoded yet.
    Loading,
    /// Uploaded to the GPU and ready to draw: the embedded JPEG, or the RAW once decoded.
    Ready(ViewerTexture),
    /// The embedded preview could not be read, for this reason.
    Failed(String),
}

/// How far the shown file's RAW decode is.
pub enum RawDecode {
    /// Waits for the embedded JPEG, which is shown first.
    AwaitingEmbedded,
    /// Starts at this instant, unless another file is shown first.
    Scheduled(Instant),
    /// Running on a worker thread.
    Running,
    /// Decoded: the viewer shows the RAW.
    Done,
    /// Failed for this reason: the viewer keeps the embedded JPEG.
    Failed(String),
}

/// The preview of one file at a time: the one shown in the viewer.
///
/// Only that file's texture is kept, since a full-size preview takes tens of megabytes.
/// Showing another file, or dropping this, skips loads that have not started yet.
pub struct FramePreview {
    /// The file shown in the viewer, if any.
    path: Option<PathBuf>,
    /// How the camera was held for that file, to show its decoded RAW upright.
    orientation: Orientation,
    state: PreviewState,
    raw: RawDecode,
    sender: Sender<LoadedPreview>,
    receiver: Receiver<LoadedPreview>,
    /// Cancels the loads of `path` when another file is shown.
    cancel: CancelToken,
}

impl FramePreview {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            path: None,
            orientation: Orientation::Upright,
            state: PreviewState::Loading,
            raw: RawDecode::AwaitingEmbedded,
            sender,
            receiver,
            cancel: CancelToken::new(),
        }
    }

    /// Starts loading the preview of `path`, unless it is already the one shown. It is
    /// shown turned upright by `orientation`.
    pub fn show(&mut self, path: &Path, orientation: Orientation, egui_ctx: &egui::Context) {
        if self.path.as_deref() == Some(path) {
            return;
        }
        self.cancel.cancel();
        self.cancel = CancelToken::new();
        self.path = Some(path.to_owned());
        self.orientation = orientation;
        self.state = PreviewState::Loading;
        self.raw = RawDecode::AwaitingEmbedded;
        self.spawn_load(path.to_owned(), PreviewSource::EmbeddedJpeg, egui_ctx);
    }

    /// Uploads finished previews and starts the RAW decode when due. Call once per frame.
    pub fn poll(&mut self, egui_ctx: &egui::Context) {
        while let Ok(loaded) = self.receiver.try_recv() {
            self.receive(loaded, egui_ctx);
        }
        self.start_raw_decode_when_due(egui_ctx);
    }

    /// The file shown in the viewer and what can be drawn for it, if a file is shown.
    pub fn shown(&self) -> Option<(&Path, &PreviewState)> {
        let path = self.path.as_deref()?;
        Some((path, &self.state))
    }

    /// How far the shown file's RAW decode is, if a file is shown.
    pub fn raw_decode(&self) -> Option<&RawDecode> {
        self.path.as_ref().map(|_| &self.raw)
    }

    fn receive(&mut self, loaded: LoadedPreview, egui_ctx: &egui::Context) {
        // Previews of files shown earlier arrive late when the user scrubs quickly.
        if self.path.as_deref() != Some(loaded.path.as_path()) {
            return;
        }
        let name = display_name(&loaded.path);
        match loaded.source {
            PreviewSource::EmbeddedJpeg => self.receive_embedded(&name, loaded.result, egui_ctx),
            PreviewSource::Raw => self.receive_raw(&name, loaded.result, egui_ctx),
        }
    }

    fn receive_embedded(
        &mut self,
        name: &str,
        result: anyhow::Result<LookPreviews>,
        egui_ctx: &egui::Context,
    ) {
        self.state = match result {
            Ok(previews) => {
                tracing::debug!("{name}: embedded preview is {}", previews.base.size());
                PreviewState::Ready(ViewerTexture::upload_looks(egui_ctx, name, &previews))
            }
            Err(error) => {
                tracing::warn!("{name}: {error:#}");
                PreviewState::Failed(format!("{error:#}"))
            }
        };
        // Scheduling the RAW only now means it always replaces the JPEG, never the reverse.
        self.raw = RawDecode::Scheduled(Instant::now() + RAW_DECODE_DELAY);
    }

    fn receive_raw(
        &mut self,
        name: &str,
        result: anyhow::Result<LookPreviews>,
        egui_ctx: &egui::Context,
    ) {
        match result {
            Ok(previews) => {
                tracing::debug!("{name}: RAW preview is {}", previews.base.size());
                let texture = ViewerTexture::upload_looks(egui_ctx, name, &previews);
                self.state = PreviewState::Ready(texture);
                self.raw = RawDecode::Done;
            }
            Err(error) => {
                tracing::warn!("{name}: {error:#}");
                self.raw = RawDecode::Failed(format!("{error:#}"));
            }
        }
    }

    fn start_raw_decode_when_due(&mut self, egui_ctx: &egui::Context) {
        let RawDecode::Scheduled(start_at) = self.raw else {
            return;
        };
        let Some(path) = self.path.clone() else {
            return;
        };
        let wait = start_at.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            egui_ctx.request_repaint_after(wait);
            return;
        }
        self.raw = RawDecode::Running;
        self.spawn_load(path, PreviewSource::Raw, egui_ctx);
    }

    fn spawn_load(&self, path: PathBuf, source: PreviewSource, egui_ctx: &egui::Context) {
        let sender = self.sender.clone();
        let cancel = self.cancel.clone();
        let max_edge = max_texture_edge(egui_ctx);
        let orientation = self.orientation;
        let egui_ctx = egui_ctx.clone();
        rayon::spawn(move || {
            if cancel.is_cancelled() {
                return;
            }
            let result = source.load(&path, orientation, max_edge);
            // Another file was shown meanwhile, so nobody needs this one.
            if cancel.is_cancelled() {
                return;
            }
            // A send error means the folder was closed meanwhile.
            let _ = sender.send(LoadedPreview {
                path,
                source,
                result,
            });
            egui_ctx.request_repaint();
        });
    }
}

impl Drop for FramePreview {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

/// The longest edge the GPU accepts for a texture.
pub fn max_texture_edge(egui_ctx: &egui::Context) -> u32 {
    let side = egui_ctx.input(|input| input.max_texture_side);
    u32::try_from(side).unwrap_or(u32::MAX)
}
