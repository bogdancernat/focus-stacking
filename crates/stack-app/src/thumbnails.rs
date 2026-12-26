//! Thumbnails of RAW files, made from their embedded previews on rayon's thread pool.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};

use eframe::egui;
use egui::{ColorImage, TextureHandle, TextureOptions};
use stack_core::{CancelToken, PreviewError, PreviewImage};

use crate::display_text::{display_name, error_message};

/// Longest edge of a thumbnail, in pixels: sharp in the filmstrip on a 2× display.
pub const THUMBNAIL_EDGE: u32 = 256;

/// Longest edge of a large thumbnail, in pixels: about the size of a print in the
/// viewer's pile on a 2× display. Results are cached with one this large.
pub const LARGE_THUMBNAIL_EDGE: u32 = 900;

/// A thumbnail made on a worker thread, on its way to the UI thread.
struct LoadedThumbnail {
    path: PathBuf,
    result: Result<PreviewImage, PreviewError>,
}

/// The state of one file's thumbnail.
pub enum Thumbnail {
    /// A worker is still decoding it.
    Loading,
    /// Uploaded to the GPU and ready to draw.
    Ready(TextureHandle),
    /// There is nothing to show: the image could not be read, and the reason was
    /// logged, or there is none.
    Failed,
}

/// The thumbnails of one folder's files, loaded in the background on request.
///
/// Dropping it skips the loads that have not started yet.
pub struct Thumbnails {
    max_edge: u32,
    thumbnails: HashMap<PathBuf, Thumbnail>,
    sender: Sender<LoadedThumbnail>,
    receiver: Receiver<LoadedThumbnail>,
    cancel: CancelToken,
}

impl Thumbnails {
    /// Thumbnails at most `max_edge` pixels on their longest edge.
    pub fn new(max_edge: u32) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            max_edge,
            thumbnails: HashMap::new(),
            sender,
            receiver,
            cancel: CancelToken::new(),
        }
    }

    /// Starts loading the thumbnails of `paths` that were not requested before.
    ///
    /// They load in request order, so request the most visible ones first.
    pub fn request<'a>(
        &mut self,
        paths: impl IntoIterator<Item = &'a Path>,
        egui_ctx: &egui::Context,
    ) {
        for path in paths {
            if self.thumbnails.contains_key(path) {
                continue;
            }
            self.thumbnails.insert(path.to_owned(), Thumbnail::Loading);
            self.spawn_load(path.to_owned(), egui_ctx.clone());
        }
    }

    /// Forgets the thumbnails of `paths`, because the files changed or went. The next
    /// request reads them again.
    pub fn forget(&mut self, paths: &[PathBuf]) {
        for path in paths {
            self.thumbnails.remove(path);
        }
    }

    /// Lets go of every thumbnail but those of the files `is_needed` picks.
    pub fn keep_only(&mut self, is_needed: impl Fn(&Path) -> bool) {
        self.thumbnails.retain(|path, _| is_needed(path));
    }

    /// Uploads the thumbnails that finished loading. Call once per frame.
    pub fn poll(&mut self, egui_ctx: &egui::Context) {
        for loaded in self.receiver.try_iter() {
            let name = display_name(&loaded.path);
            let thumbnail = match loaded.result {
                Ok(preview) => Thumbnail::Ready(upload(egui_ctx, &name, &preview)),
                Err(error) => {
                    let message = error_message(&error);
                    tracing::warn!("{name}: cannot make thumbnail: {message}");
                    Thumbnail::Failed
                }
            };
            self.thumbnails.insert(loaded.path, thumbnail);
        }
    }

    /// The thumbnail of `path`, or `None` if it was never requested.
    pub fn get(&self, path: &Path) -> Option<&Thumbnail> {
        self.thumbnails.get(path)
    }

    fn spawn_load(&self, path: PathBuf, egui_ctx: egui::Context) {
        let sender = self.sender.clone();
        let cancel = self.cancel.clone();
        let max_edge = self.max_edge;
        rayon::spawn(move || {
            if cancel.is_cancelled() {
                return;
            }
            let result = stack_core::read_embedded_preview(&path)
                .map(|preview| preview.into_thumbnail(max_edge));
            // A send error means the folder was closed meanwhile, so nobody needs it.
            let _ = sender.send(LoadedThumbnail { path, result });
            egui_ctx.request_repaint();
        });
    }
}

impl Drop for Thumbnails {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

/// Uploads `preview` to the GPU as a texture named `name`.
pub fn upload(egui_ctx: &egui::Context, name: &str, preview: &PreviewImage) -> TextureHandle {
    egui_ctx.load_texture(name, color_image(preview), TextureOptions::LINEAR)
}

/// `preview` in egui's own image format, ready to upload.
pub fn color_image(preview: &PreviewImage) -> ColorImage {
    let size = preview.size();
    let pixel_size = [to_usize(size.width), to_usize(size.height)];
    ColorImage::from_rgba_unmultiplied(pixel_size, preview.pixels())
}

fn to_usize(value: u32) -> usize {
    usize::try_from(value).expect("u32 always fits in usize on 64-bit targets")
}
