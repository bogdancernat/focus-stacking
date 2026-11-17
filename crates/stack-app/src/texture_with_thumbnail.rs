//! An image shown both in the viewer and as a filmstrip tile: a stack's result or its
//! depth map.

use eframe::egui;
use egui::TextureHandle;
use stack_core::PreviewImage;

use crate::thumbnails;
use crate::viewer_texture::ViewerTexture;

/// An image made on a worker thread for the viewer, with its filmstrip thumbnail.
pub struct PreviewWithThumbnail {
    pub preview: PreviewImage,
    pub thumbnail: PreviewImage,
}

impl PreviewWithThumbnail {
    /// Pairs `preview` with a thumbnail of it.
    /// Shrinking a full-size image takes a while: call it off the UI thread.
    pub fn new(preview: PreviewImage) -> Self {
        let thumbnail = preview.thumbnail(thumbnails::THUMBNAIL_EDGE);
        Self { preview, thumbnail }
    }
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
            texture: ViewerTexture::upload(egui_ctx, name, &image.preview),
            thumbnail: thumbnails::upload(egui_ctx, &thumbnail_name, &image.thumbnail),
        }
    }
}
