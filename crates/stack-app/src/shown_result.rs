//! The one finished result the viewer shows, and loading it in the background.

use std::time::Instant;

use eframe::egui;
use stack_core::{
    DepthMap, DisplayLook, FrameShares, LinearImage, Orientation, PreviewImage, ResultCache,
};

use crate::background_job::BackgroundJob;
use crate::frame_preview::max_texture_edge;
use crate::stack_result::StoredResult;
use crate::texture_with_thumbnail::{PreviewWithThumbnail, TextureWithThumbnail};

/// A finished stack's image and depth map, made small enough to upload, with their
/// filmstrip thumbnails, and how much each frame added to it.
pub struct ResultPreviews {
    /// The result in sRGB, shrunk to fit a texture if needed.
    pub image: PreviewWithThumbnail,
    /// The depth map in gray levels, nearest white, shrunk like `image`.
    pub depth: PreviewWithThumbnail,
    /// Each stacked frame's share of the full-size depth map.
    pub shares: FrameShares,
}

impl ResultPreviews {
    /// Makes the previews of `image` and `depth`, at most `max_edge` pixels on a side
    /// and turned upright by `orientation`, how the camera was held for the stack.
    /// Slow for a full-size result: call it off the UI thread.
    pub fn of(
        image: &LinearImage,
        depth: &DepthMap,
        max_edge: u32,
        orientation: Orientation,
    ) -> Self {
        // Shrunk first, so turning moves fewer pixels.
        let image_preview =
            PreviewImage::from_linear(image, DisplayLook::Neutral).into_thumbnail(max_edge);
        let depth_preview = depth.to_preview().into_thumbnail(max_edge);
        Self {
            image: PreviewWithThumbnail::new(image_preview.upright(orientation)),
            depth: PreviewWithThumbnail::new(depth_preview.upright(orientation)),
            shares: FrameShares::of(depth),
        }
    }
}

/// A stack's result, uploaded for the viewer and the filmstrip.
pub struct ShownResult {
    /// Index of the stack in the opened folder.
    pub stack: usize,
    /// The stacked image.
    pub image: TextureWithThumbnail,
    /// The depth map.
    pub depth: TextureWithThumbnail,
    /// Each stacked frame's share of the result.
    pub shares: FrameShares,
}

impl ShownResult {
    /// Uploads `previews` as the result of the stack at index `stack`.
    pub fn upload(stack: usize, previews: ResultPreviews, egui_ctx: &egui::Context) -> Self {
        Self {
            stack,
            image: TextureWithThumbnail::upload(egui_ctx, "stack result", &previews.image),
            depth: TextureWithThumbnail::upload(egui_ctx, "depth map", &previews.depth),
            shares: previews.shares,
        }
    }
}

/// A stack's result being read and shrunk for display, on a background thread.
pub struct ResultLoad {
    /// Index of the stack in the opened folder.
    pub stack: usize,
    job: BackgroundJob<ResultPreviews>,
}

impl ResultLoad {
    /// Starts making the previews of `stored`, the result of the stack at index `stack`,
    /// turned upright by `orientation`.
    pub fn start(
        stack: usize,
        stored: StoredResult,
        orientation: Orientation,
        cache: ResultCache,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<Self> {
        let max_edge = max_texture_edge(egui_ctx);
        let job = BackgroundJob::spawn("result load", egui_ctx, move |_| {
            let started = Instant::now();
            let previews = stored.read(&cache, |image, depth| {
                ResultPreviews::of(image, depth, max_edge, orientation)
            })?;
            let number = stack + 1;
            tracing::debug!(
                "Loaded the result of Stack {number} in {:.0?}",
                started.elapsed()
            );
            Ok(previews)
        })?;
        Ok(Self { stack, job })
    }

    /// Returns the previews, or why they couldn't be made, once done. Call once per frame.
    pub fn poll(&mut self) -> Option<anyhow::Result<ResultPreviews>> {
        self.job.poll()
    }
}
