//! Starting to retouch the shown result, or saying why it can't be.

use std::sync::Arc;

use anyhow::Context as _;
use eframe::egui;

use super::StackerApp;
use crate::excluded_frames;
use crate::result_display::ResultDisplay;
use crate::retouch_session::RetouchSession;
use crate::retouch_source::SourceFrames;
use crate::stack_result::StoredResult;

impl StackerApp {
    /// Starts retouching the shown result, or says why it can't be.
    pub(super) fn start_retouch(&mut self, egui_ctx: &egui::Context) -> anyhow::Result<()> {
        let (Some(stack), Some(folder)) = (self.selected_stack(), &self.folder) else {
            return Ok(());
        };
        let frames = folder.selected_stack().map(|(frames, _)| frames);
        let (Some(frames), Some(result), Some(shown)) =
            (frames, self.results.get(stack), self.results.shown(stack))
        else {
            return Ok(());
        };
        let gpu = self.gpu.clone().context("retouching needs a GPU")?;
        let StoredResult::Cached(key) = result.stored else {
            anyhow::bail!("this result couldn't be saved to the cache, so it can't be retouched");
        };
        let placements = self
            .cache
            .placements(key)
            .context("cannot read how the frames line up; restack to retouch")?
            .filter(|placements| placements.frame_count() == result.stacked_frames.len());
        let Some(placements) = placements else {
            self.show_notice(
                "Restack this stack to retouch it: its result was made by an older version"
                    .to_owned(),
            );
            return Ok(());
        };
        let display = ResultDisplay::of(frames);
        let orientation = display.orientation;
        // Painting updates the texture in place, so it must not be a shrunken copy.
        let upright = orientation.upright_size(result.size);
        if shown.image.texture.size() != [upright.width as usize, upright.height as usize] {
            anyhow::bail!(
                "this result is too large for the GPU to show in full, so it can't be retouched"
            );
        }
        let source_frames = SourceFrames {
            gpu,
            size: result.size,
            frames: excluded_frames::subset(frames, &result.stacked_frames).frames,
            placements: Arc::new(placements),
            orientation,
            // Three small curves.
            curves: shown.curves.clone(),
        };
        let session = RetouchSession::start(
            (stack, key),
            display,
            source_frames,
            result.stacked_frames.clone(),
            self.viewport.centre(),
            self.cache.clone(),
            egui_ctx,
        )?;
        tracing::info!("Retouching the result of Stack {}", stack + 1);
        self.retouch = Some(session);
        Ok(())
    }
}
