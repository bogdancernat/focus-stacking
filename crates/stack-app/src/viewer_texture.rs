//! An image uploaded for the viewer in each of its looks, with the blurred copy glass
//! panels show over it.

use eframe::egui;
use egui::{Pos2, Rect, TextureHandle, TextureId, TextureOptions, Vec2};
use stack_core::PreviewImage;

use crate::blurred_copy::{self, BlurredCopy};
use crate::look_previews::LookPreviews;
use crate::thumbnails;
use crate::viewer_look::ViewerLook;

/// An image the viewer can show, uploaded to the GPU in each of its looks.
pub struct ViewerTexture {
    /// Without the camera look: as it will be exported, or the image's only look.
    base: TextureLayer,
    /// With the camera's tones, when they could be matched.
    camera: Option<TextureLayer>,
}

/// One look of an image, uploaded to the GPU.
pub struct TextureLayer {
    /// The image itself.
    pub image: TextureHandle,
    /// Its blurred copy, which glass panels show where they cover the image.
    pub backdrop: Backdrop,
}

impl ViewerTexture {
    /// Uploads each look of `previews` as textures named after `name`.
    pub fn upload(egui_ctx: &egui::Context, name: &str, previews: &LookPreviews) -> Self {
        let camera_name = format!("{name} camera look");
        Self {
            base: TextureLayer::upload(egui_ctx, name, &previews.base),
            camera: previews
                .camera
                .as_ref()
                .map(|camera| TextureLayer::upload(egui_ctx, &camera_name, camera)),
        }
    }

    /// The layer to show for `look`: the camera's, when asked for and there is one.
    pub fn shown(&self, look: ViewerLook) -> &TextureLayer {
        match (look, &self.camera) {
            (ViewerLook::Camera, Some(camera)) => camera,
            (ViewerLook::Camera | ViewerLook::AsExported, _) => &self.base,
        }
    }

    /// Width and height of the uploaded image, in pixels.
    pub fn size(&self) -> [usize; 2] {
        self.base.image.size()
    }

    /// Replaces the part of the image whose top-left pixel is at `position` with
    /// `previews`. The blurred copy stays: it is too coarse to show a retouch.
    pub fn update(&mut self, position: [usize; 2], previews: &LookPreviews) {
        let set = |layer: &mut TextureLayer, preview: &PreviewImage| {
            let image = thumbnails::color_image(preview);
            layer
                .image
                .set_partial(position, image, TextureOptions::LINEAR);
        };
        set(&mut self.base, &previews.base);
        if let (Some(layer), Some(preview)) = (&mut self.camera, &previews.camera) {
            set(layer, preview);
        }
    }

    /// Whether the image has a camera look besides its base one.
    pub fn has_camera_look(&self) -> bool {
        self.camera.is_some()
    }
}

impl TextureLayer {
    fn upload(egui_ctx: &egui::Context, name: &str, preview: &PreviewImage) -> Self {
        Self {
            image: thumbnails::upload(egui_ctx, name, preview),
            backdrop: Backdrop::upload(egui_ctx, name, preview),
        }
    }
}

/// A blurred copy of an image, with a transparent border, uploaded to the GPU.
pub struct Backdrop {
    texture: TextureHandle,
    /// Size of the copy without its border, in texels.
    inner_size: Vec2,
}

/// Where a [`Backdrop`] lies on screen so that it lines up with its image.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedBackdrop {
    pub texture: TextureId,
    /// The screen area the whole texture, border included, covers.
    pub rect: Rect,
}

impl Backdrop {
    fn upload(egui_ctx: &egui::Context, name: &str, preview: &PreviewImage) -> Self {
        let copy = BlurredCopy::of(preview);
        let [width, height] = copy.inner_size();
        let inner_size = Vec2::new(width as f32, height as f32);
        let name = format!("{name} backdrop");
        let texture = egui_ctx.load_texture(name, copy.into_color_image(), TextureOptions::LINEAR);
        Self {
            texture,
            inner_size,
        }
    }

    /// Where the copy goes when its image is drawn at `image_rect`.
    pub fn placed(&self, image_rect: Rect) -> PlacedBackdrop {
        let texel = image_rect.size() / self.inner_size;
        let border = texel * f32::from(blurred_copy::BORDER);
        PlacedBackdrop {
            texture: self.texture.id(),
            rect: image_rect.expand2(border),
        }
    }
}

impl PlacedBackdrop {
    /// Texture coordinates of the part of the copy under the screen area `area`.
    /// Past the copy's edges they leave `0..=1`, where sampling repeats the border.
    pub fn uv(&self, area: Rect) -> Rect {
        let to_uv = |point: Pos2| ((point - self.rect.min) / self.rect.size()).to_pos2();
        Rect::from_min_max(to_uv(area.min), to_uv(area.max))
    }
}
