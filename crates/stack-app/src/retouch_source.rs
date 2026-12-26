//! The frame a retouch copies from: loaded in the background and lined up with the
//! result, one frame at a time.

use std::sync::Arc;

use anyhow::Context as _;
use eframe::egui;
use stack_core::{
    Cancelled, Frame, FramePlacements, GpuContext, ImageSize, LinearImage, Orientation, ToneCurves,
};

use crate::background_job::BackgroundJob;
use crate::display_text::display_name;
use crate::frame_preview::max_texture_edge;
use crate::look_previews::LookPreviews;
use crate::viewer_texture::ViewerTexture;

/// What loading any of a result's frames needs.
pub struct SourceFrames {
    pub gpu: GpuContext,
    /// The frames the result was stacked from, in the order the depth map numbers them.
    pub frames: Vec<Frame>,
    /// Shared with the loading thread.
    pub placements: Arc<FramePlacements>,
    /// Width and height of the result.
    pub size: ImageSize,
    pub orientation: Orientation,
    /// The result's own camera look, so a frame shows in the same tones.
    pub curves: Option<ToneCurves>,
}

/// A frame lined up with the result, ready to show.
struct PlacedSource {
    /// Its position among the stacked frames.
    index: usize,
    image: LinearImage,
    texture: ViewerTexture,
}

/// A frame being loaded.
struct SourceLoad {
    index: usize,
    job: BackgroundJob<(LinearImage, LookPreviews)>,
}

/// The frame picked to copy from, by position among the stacked frames.
#[derive(Default)]
pub struct RetouchSource {
    picked: Option<usize>,
    /// The last frame loaded. Another one than `picked` until that has loaded.
    placed: Option<PlacedSource>,
    /// At most one frame loads at a time: each takes over 600 MB while it does.
    loading: Option<SourceLoad>,
}

impl RetouchSource {
    /// Picks the frame at `index`. It loads as [`Self::poll`] is called.
    pub fn pick(&mut self, index: usize) {
        self.picked = Some(index);
        if let Some(load) = self.loading.as_ref().filter(|load| load.index != index) {
            load.job.cancel();
        }
    }

    /// The position of the picked frame among the stacked ones.
    pub fn picked(&self) -> Option<usize> {
        self.picked
    }

    /// The picked frame as the viewer shows it, once it has loaded.
    pub fn texture(&self) -> Option<&ViewerTexture> {
        self.picked_source().map(|source| &source.texture)
    }

    /// The picked frame's pixels, once it has loaded.
    pub fn image(&self) -> Option<&LinearImage> {
        self.picked_source().map(|source| &source.image)
    }

    /// Picks up a loaded frame, and starts loading the picked one if needed. Call once
    /// per frame.
    ///
    /// If a frame can't be loaded, goes back to the last one that could, and returns why.
    pub fn poll(&mut self, frames: &SourceFrames, egui_ctx: &egui::Context) -> anyhow::Result<()> {
        if let Some(load) = &mut self.loading {
            let Some(outcome) = load.job.poll() else {
                return Ok(());
            };
            let index = load.index;
            self.loading = None;
            match outcome {
                Ok((image, previews)) => {
                    let texture = ViewerTexture::upload(egui_ctx, "retouch source", &previews);
                    self.placed = Some(PlacedSource {
                        index,
                        image,
                        texture,
                    });
                }
                // Another frame was picked meanwhile, and loads next.
                Err(error) if error.is::<Cancelled>() => {}
                Err(error) => {
                    self.picked = self.placed.as_ref().map(|source| source.index);
                    return Err(error);
                }
            }
        }
        if let Some(index) = self.picked
            && self.picked_source().is_none()
        {
            self.loading = Some(start_load(index, frames, egui_ctx)?);
        }
        Ok(())
    }

    fn picked_source(&self) -> Option<&PlacedSource> {
        self.placed
            .as_ref()
            .filter(|source| Some(source.index) == self.picked)
    }
}

/// Starts loading the frame at `index` of `frames`.
fn start_load(
    index: usize,
    frames: &SourceFrames,
    egui_ctx: &egui::Context,
) -> anyhow::Result<SourceLoad> {
    let max_edge = max_texture_edge(egui_ctx);
    let (size, orientation) = (frames.size, frames.orientation);
    // All cheap to clone: GPU handles, one path with its capture info, a shared list
    // and three small curves.
    let gpu = frames.gpu.clone();
    let frame = frames
        .frames
        .get(index)
        .cloned()
        .with_context(|| format!("the result has no frame {index}"))?;
    let placements = Arc::clone(&frames.placements);
    let curves = frames.curves.clone();
    let job = BackgroundJob::spawn("retouch source", egui_ctx, move |job| {
        let placed = stack_core::place_frame_on_gpu(&gpu, &frame, index, &placements, job);
        let image = match placed {
            Ok(image) => image,
            // Kept bare, so picking another frame can be told apart from a failure.
            Err(stack_core::StackError::Cancelled(cancelled)) => return Err(cancelled.into()),
            Err(error) => {
                let name = display_name(&frame.path).into_owned();
                return Err(anyhow::Error::new(error).context(format!("cannot copy from {name}")));
            }
        };
        anyhow::ensure!(
            image.size() == size,
            "frame {} doesn't line up with the result; restack to retouch",
            index + 1
        );
        job.check_cancelled()?;
        let previews = LookPreviews::render(&image, curves.as_ref(), max_edge, orientation);
        Ok((image, previews))
    })?;
    Ok(SourceLoad { index, job })
}
