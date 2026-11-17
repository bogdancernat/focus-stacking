//! The two ways to get a viewable image of a RAW file: fast and approximate, or slow and exact.

use std::path::Path;
use std::time::Instant;

use anyhow::Context as _;
use stack_core::Orientation;

use crate::camera_look;
use crate::display_text::display_name;
use crate::look_previews::LookPreviews;

/// Where a file's preview comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewSource {
    /// The JPEG the camera embedded in the file. Ready in milliseconds,
    /// but smaller and with the camera's own processing.
    EmbeddedJpeg,
    /// The sensor data, decoded the way it will be stacked. Takes about a second.
    /// Rendered as it will be exported, and matched to the embedded JPEG's tones.
    Raw,
}

impl PreviewSource {
    /// Loads the preview of `path`, shrunk to fit within `max_edge` × `max_edge` pixels
    /// and turned upright by `orientation`, how the camera was held.
    ///
    /// Blocks for as long as decoding takes, so call it on a worker thread.
    pub fn load(
        self,
        path: &Path,
        orientation: Orientation,
        max_edge: u32,
    ) -> anyhow::Result<LookPreviews> {
        let started = Instant::now();
        let previews = match self {
            // Read upright already: it reads the orientation from the file itself.
            Self::EmbeddedJpeg => {
                let jpeg = stack_core::read_embedded_preview(path)
                    .context("cannot read the embedded preview")?;
                LookPreviews::single(jpeg.into_thumbnail(max_edge))
            }
            Self::Raw => {
                let linear = stack_core::decode_raw(path).context("cannot decode the RAW file")?;
                let curves = camera_look::fit_to_embedded(path, &linear);
                LookPreviews::render(&linear, curves.as_ref(), max_edge, orientation)
            }
        };
        tracing::debug!(
            "{}: loaded {self:?} preview in {:.0?}",
            display_name(path),
            started.elapsed()
        );
        Ok(previews)
    }
}
