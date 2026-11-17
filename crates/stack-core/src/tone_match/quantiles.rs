//! Evenly spaced quantiles of an image's color channels: the points tone matching pairs up.

use std::array;

/// Quantiles taken per channel, from the darkest sample to the brightest.
/// Enough for the curve through them to follow a camera's tone curve smoothly;
/// more make no visible difference.
pub(crate) const QUANTILE_COUNT: usize = 256;

/// At most this many pixels are sampled per image. A quarter million give the same
/// quantiles as all 20 million to well within one 8-bit level, and sort in milliseconds.
const MAX_SAMPLES: usize = 1 << 18;

/// Color channels matched: red, green and blue. Alpha is left alone.
pub(crate) const COLOR_CHANNELS: usize = 3;

/// One channel's quantiles in linear light, darkest first.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Quantiles([f32; QUANTILE_COUNT]);

impl Quantiles {
    /// The quantiles of each color channel of `samples`, given as linear RGB pixels.
    /// Values that aren't finite are skipped.
    ///
    /// Returns `None` when a channel has no finite value, as in an empty image.
    pub(crate) fn per_channel(
        samples: impl Iterator<Item = [f32; COLOR_CHANNELS]>,
    ) -> Option<[Self; COLOR_CHANNELS]> {
        let mut channels: [Vec<f32>; COLOR_CHANNELS] = Default::default();
        for pixel in samples {
            for (channel, value) in channels.iter_mut().zip(pixel) {
                if value.is_finite() {
                    channel.push(value);
                }
            }
        }
        let [red, green, blue] = channels.map(Self::of);
        Some([red?, green?, blue?])
    }

    /// The quantiles, darkest first.
    pub(crate) fn values(&self) -> &[f32; QUANTILE_COUNT] {
        &self.0
    }

    fn of(mut values: Vec<f32>) -> Option<Self> {
        let last = values.len().checked_sub(1)?;
        values.sort_unstable_by(f32::total_cmp);
        Some(Self(array::from_fn(|quantile| {
            values[quantile * last / (QUANTILE_COUNT - 1)]
        })))
    }
}

/// Every how many pixels to sample an image of `pixel_count` pixels, so that at most
/// [`MAX_SAMPLES`] are taken.
pub(crate) fn sample_stride(pixel_count: usize) -> usize {
    pixel_count.div_ceil(MAX_SAMPLES).max(1)
}
