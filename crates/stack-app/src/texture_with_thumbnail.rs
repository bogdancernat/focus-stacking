//! An image shown both in the viewer and as a filmstrip tile: a stack's result or its
//! depth map.

use eframe::egui;
use egui::TextureHandle;
use stack_core::PreviewImage;

use crate::look_previews::LookPreviews;
use crate::thumbnails;
use crate::viewer_texture::ViewerTexture;

/// An image made on a worker thread for the viewer, in its looks, with its filmstrip
/// thumbnail.
pub struct PreviewWithThumbnail {
    pub previews: LookPreviews,
    /// In the camera look when there is one, like the frames' thumbnails.
    pub thumbnail: PreviewImage,
}

impl PreviewWithThumbnail {
    /// Pairs `previews` with a thumbnail.
    /// Shrinking a full-size image takes a while: call it off the UI thread.
    pub fn new(previews: LookPreviews) -> Self {
        let thumbnail = shrunk(&previews, thumbnails::THUMBNAIL_EDGE);
        Self {
            previews,
            thumbnail,
        }
    }

    /// A larger thumbnail, to cache beside a result. Slow, like [`Self::new`].
    pub fn large_thumbnail(&self) -> PreviewImage {
        shrunk(&self.previews, thumbnails::LARGE_THUMBNAIL_EDGE)
    }
}

/// `previews` at most `max_edge` pixels on a side, in the camera look when there is one.
fn shrunk(previews: &LookPreviews, max_edge: u32) -> PreviewImage {
    let source = previews.camera.as_ref().unwrap_or(&previews.base);
    source.thumbnail(max_edge)
}

/// An image uploaded for the viewer, with its filmstrip thumbnail.
pub struct TextureWithThumbnail {
    pub texture: ViewerTexture,
    pub thumbnail: TextureHandle,
}

impl TextureWithThumbnail {
    /// Uploads `image` and its thumbnail as textures named after `name`.
    pub fn upload(egui_ctx: &egui::Context, name: &str, image: &PreviewWithThumbnail) -> Self {
        let thumbnail_name = format!("{name} thumbnail");
        Self {
            texture: ViewerTexture::upload(egui_ctx, name, &image.previews),
            thumbnail: thumbnails::upload(egui_ctx, &thumbnail_name, &image.thumbnail),
        }
    }
}
