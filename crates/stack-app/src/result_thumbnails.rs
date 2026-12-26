//! Thumbnails of stacked results for the library, read from the result cache on
//! rayon's thread pool.

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};

use eframe::egui;
use egui::TextureHandle;
use stack_core::{CacheKey, CancelToken, PreviewImage, ResultCache};

use crate::thumbnails::{self, Thumbnail};

/// A result's thumbnail read on a worker thread, on its way to the UI thread.
struct LoadedThumbnail {
    key: CacheKey,
    /// `None` when the result has no thumbnail, or it couldn't be read.
    preview: Option<PreviewImage>,
}

/// The thumbnails of the shown folder's results, by the stacks' cache keys, loaded in
/// the background on request.
///
/// Dropping it skips the loads that have not started yet.
pub struct ResultThumbnails {
    max_edge: u32,
    cache: ResultCache,
    /// [`Thumbnail::Failed`] stands for a result without a thumbnail.
    thumbnails: HashMap<CacheKey, Thumbnail>,
    sender: Sender<LoadedThumbnail>,
    receiver: Receiver<LoadedThumbnail>,
    cancel: CancelToken,
}

impl ResultThumbnails {
    /// Thumbnails read from `cache`, at most `max_edge` pixels on their longest edge.
    pub fn new(cache: ResultCache, max_edge: u32) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self {
            max_edge,
            cache,
            thumbnails: HashMap::new(),
            sender,
            receiver,
            cancel: CancelToken::new(),
        }
    }

    /// Starts loading the thumbnails of the results under `keys` that were not
    /// requested before, or were forgotten since.
    pub fn request(&mut self, keys: impl IntoIterator<Item = CacheKey>, egui_ctx: &egui::Context) {
        for key in keys {
            if self.thumbnails.contains_key(&key) {
                continue;
            }
            self.thumbnails.insert(key, Thumbnail::Loading);
            self.spawn_load(key, egui_ctx.clone());
        }
    }

    /// Uploads the thumbnails that finished loading. Call once per frame.
    pub fn poll(&mut self, egui_ctx: &egui::Context) {
        for loaded in self.receiver.try_iter() {
            // One forgotten or lent while it loaded may show an older result.
            if !matches!(self.thumbnails.get(&loaded.key), Some(Thumbnail::Loading)) {
                continue;
            }
            let thumbnail = match loaded.preview {
                Some(preview) => {
                    let name = format!("result {} thumbnail", loaded.key);
                    Thumbnail::Ready(thumbnails::upload(egui_ctx, &name, &preview))
                }
                None => Thumbnail::Failed,
            };
            self.thumbnails.insert(loaded.key, thumbnail);
        }
    }

    /// The thumbnail of the result under `key`, once it is loaded. `None` while it
    /// loads, or when the result has none.
    pub fn get(&self, key: CacheKey) -> Option<&Thumbnail> {
        self.thumbnails
            .get(&key)
            .filter(|thumbnail| matches!(thumbnail, Thumbnail::Ready(_)))
    }

    /// Forgets the thumbnail of the result under `key`, because the result changed or
    /// went. The next request reads it again.
    pub fn forget(&mut self, key: CacheKey) {
        self.thumbnails.remove(&key);
    }

    /// Lets go of every thumbnail but those of the results under `keys`.
    pub fn keep_only(&mut self, keys: &[CacheKey]) {
        self.thumbnails.retain(|key, _| keys.contains(key));
    }

    /// Lends `texture`, the shown result's own thumbnail, to the result under `key`
    /// while it has none loaded: it was stacked before thumbnails were kept, or is kept
    /// only in memory.
    pub fn lend(&mut self, key: CacheKey, texture: &TextureHandle) {
        if self.get(key).is_none() {
            self.thumbnails
                .insert(key, Thumbnail::Ready(texture.clone()));
        }
    }

    fn spawn_load(&self, key: CacheKey, egui_ctx: egui::Context) {
        let cache = self.cache.clone();
        let sender = self.sender.clone();
        let cancel = self.cancel.clone();
        let max_edge = self.max_edge;
        rayon::spawn(move || {
            if cancel.is_cancelled() {
                return;
            }
            let preview = cache.thumbnail(key).unwrap_or_else(|error| {
                let error = anyhow::Error::new(error);
                tracing::warn!("Cannot read the thumbnail of result {key}: {error:#}");
                None
            });
            let preview = preview.map(|preview| preview.into_thumbnail(max_edge));
            // A send error means the folder was closed meanwhile, so nobody needs it.
            let _ = sender.send(LoadedThumbnail { key, preview });
            egui_ctx.request_repaint();
        });
    }
}

impl Drop for ResultThumbnails {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}
