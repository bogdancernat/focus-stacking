//! The tones a camera gave its own rendering of a shot, which decoded images are matched to.

use super::quantiles::{self, COLOR_CHANNELS, Quantiles};
use crate::raster::{PreviewImage, srgb};

/// Each color channel's tones in a camera-rendered image, such as the JPEG a camera
/// embeds in its RAW files.
///
/// [`ToneCurves::fit`](super::ToneCurves::fit) maps a linear image of the same scene onto it.
#[derive(Debug, Clone, PartialEq)]
pub struct ToneTarget {
    channels: [Quantiles; COLOR_CHANNELS],
}

impl ToneTarget {
    /// Measures the tones of `rendered`, an 8-bit sRGB image, on a subsample of its pixels.
    ///
    /// Returns `None` when the image has no pixels.
    pub fn of(rendered: &PreviewImage) -> Option<Self> {
        let stride = quantiles::sample_stride(rendered.size().pixel_count());
        let (pixels, _) = rendered.pixels().as_chunks::<{ PreviewImage::CHANNELS }>();
        let samples = pixels
            .iter()
            .step_by(stride)
            .map(|&[red, green, blue, _]| [red, green, blue].map(srgb::decode_byte));
        let channels = Quantiles::per_channel(samples)?;
        Some(Self { channels })
    }

    /// Each color channel's quantiles in linear light: red, green, blue.
    pub(crate) fn channels(&self) -> &[Quantiles; COLOR_CHANNELS] {
        &self.channels
    }
}
