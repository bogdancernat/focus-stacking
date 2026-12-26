//! The one finished result the viewer shows, and loading it in the background.

use std::time::Instant;

use eframe::egui;
use stack_core::{
    CacheKey, ChangedArea, DepthMap, FrameShares, ImageSize, LinearImage, Orientation, ResultCache,
    ToneCurves,
};

use crate::background_job::BackgroundJob;
use crate::camera_look;
use crate::frame_preview::max_texture_edge;
use crate::look_previews::LookPreviews;
use crate::result_display::ResultDisplay;
use crate::stack_result::StoredResult;
use crate::texture_with_thumbnail::{PreviewWithThumbnail, TextureWithThumbnail};

/// A finished stack's image and depth map, made small enough to upload, with their
/// filmstrip thumbnails, and how much each frame added to it.
pub struct ResultPreviews {
    /// The result in sRGB, shrunk to fit a texture if needed, as exported and with the
    /// camera look.
    pub image: PreviewWithThumbnail,
    /// The depth map in gray levels, nearest white, shrunk like `image`.
    pub depth: PreviewWithThumbnail,
    /// Each stacked frame's share of the full-size depth map.
    pub shares: FrameShares,
    /// The camera look the image was given, if there is one.
    pub curves: Option<ToneCurves>,
}

impl ResultPreviews {
    /// Makes the previews of `image` and `depth`, at most `max_edge` pixels on a side,
    /// shown as `display` says. The image's camera look matches the reference frame's
    /// embedded JPEG. Slow for a full-size result: call it off the UI thread.
    pub fn of(
        image: &LinearImage,
        depth: &DepthMap,
        max_edge: u32,
        display: &ResultDisplay,
    ) -> Self {
        let orientation = display.orientation;
        let target = display
            .reference_frame
            .as_deref()
            .and_then(camera_look::read_target);
        let curves = target.and_then(|target| camera_look::fit(image, &target, "Result"));
        let image_previews = LookPreviews::render(image, curves.as_ref(), max_edge, orientation);
        // Shrunk first, so turning moves fewer pixels.
        let depth_preview = depth.to_preview().into_thumbnail(max_edge);
        Self {
            image: PreviewWithThumbnail::new(image_previews),
            depth: PreviewWithThumbnail::new(LookPreviews::single(
                depth_preview.upright(orientation),
            )),
            shares: FrameShares::of(depth),
            curves,
        }
    }

    /// Stores the image's thumbnail beside its result in `cache`, under `key`, for the
    /// library and the pile. Slow: call it off the UI thread. A failure is only logged: the library then shows the first frame.
    pub fn store_thumbnail(&self, cache: &ResultCache, key: CacheKey) {
        if let Err(error) = cache.store_thumbnail(key, &self.image.large_thumbnail()) {
            let error = anyhow::Error::new(error);
            tracing::warn!("Cannot cache the thumbnail of result {key}: {error:#}");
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
    /// The image's camera look, to show a frame beside it in the same tones.
    pub curves: Option<ToneCurves>,
}

impl ShownResult {
    /// Uploads `previews` as the result of the stack at index `stack`.
    pub fn upload(stack: usize, previews: ResultPreviews, egui_ctx: &egui::Context) -> Self {
        Self {
            stack,
            image: TextureWithThumbnail::upload(egui_ctx, "stack result", &previews.image),
            depth: TextureWithThumbnail::upload(egui_ctx, "depth map", &previews.depth),
            shares: previews.shares,
            curves: previews.curves,
        }
    }

    /// Shows `changes`, parts of the stored image of size `stored`, which shows upright
    /// by `orientation`.
    pub fn show_changes(
        &mut self,
        changes: &[ChangedArea],
        stored: ImageSize,
        orientation: Orientation,
    ) {
        for change in changes {
            let size = change.image.size();
            let (left, top) = (change.x as f32, change.y as f32);
            let (right, bottom) = (left + size.width as f32, top + size.height as f32);
            // Turning the image moves which corner is the top-left one.
            let one = orientation.upright_point(left, top, stored);
            let other = orientation.upright_point(right, bottom, stored);
            let position = [one.0.min(other.0) as usize, one.1.min(other.1) as usize];
            let previews = LookPreviews::render(
                &change.image,
                self.curves.as_ref(),
                // Never shrunk: the parts must keep the uploaded image's scale.
                u32::MAX,
                orientation,
            );
            self.image.texture.update(position, &previews);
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
    /// shown as `display` says.
    pub fn start(
        stack: usize,
        stored: StoredResult,
        display: ResultDisplay,
        cache: ResultCache,
        egui_ctx: &egui::Context,
    ) -> anyhow::Result<Self> {
        let max_edge = max_texture_edge(egui_ctx);
        let job = BackgroundJob::spawn("result load", egui_ctx, move |_| {
            let started = Instant::now();
            let previews = stored.read(&cache, |image, depth| {
                ResultPreviews::of(image, depth, max_edge, &display)
            })?;
            // Results stacked before thumbnails were kept get one here, and a damaged
            // one is mended.
            if let StoredResult::Cached(key) = stored {
                previews.store_thumbnail(&cache, key);
            }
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
