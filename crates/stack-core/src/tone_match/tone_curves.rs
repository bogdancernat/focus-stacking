//! Curves that give a linear image the tones of a camera-rendered image of the same scene.

use super::channel_curve::ChannelCurve;
use super::quantiles::{self, COLOR_CHANNELS, Quantiles};
use super::tone_target::ToneTarget;
use crate::raster::LinearImage;

/// One tone curve per color channel, mapping a linear image's tones onto a [`ToneTarget`].
///
/// The curves pair each quantile of the image with the same quantile of the target
/// (histogram matching), so the two images need not be aligned, cropped or sized alike;
/// they only need to show the same scene. The camera's tone curve, brightness and
/// color balance carry over. Meant for display: exported images stay linear.
#[derive(Debug, Clone, PartialEq)]
pub struct ToneCurves {
    red: ChannelCurve,
    green: ChannelCurve,
    blue: ChannelCurve,
}

impl ToneCurves {
    /// Fits curves that map the tones of `image` onto `target`, on a subsample of its pixels.
    ///
    /// Returns `None` when a color channel of `image` has no finite value, as in an empty image.
    pub fn fit(image: &LinearImage, target: &ToneTarget) -> Option<Self> {
        let stride = quantiles::sample_stride(image.size().pixel_count());
        let (pixels, _) = image.pixels().as_chunks::<{ LinearImage::CHANNELS }>();
        let samples = pixels
            .iter()
            .step_by(stride)
            .map(|&[red, green, blue, _]| [red, green, blue]);
        let [red, green, blue] = Quantiles::per_channel(samples)?;
        let [target_red, target_green, target_blue] = target.channels();
        Some(Self {
            red: ChannelCurve::through(&red, target_red),
            green: ChannelCurve::through(&green, target_green),
            blue: ChannelCurve::through(&blue, target_blue),
        })
    }

    /// Maps one linear RGB pixel: red, green, blue.
    ///
    /// Values darker or brighter than any the curves were fitted on map to the curves'
    /// end values, so the result stays within the target's range.
    pub fn apply(&self, [red, green, blue]: [f32; COLOR_CHANNELS]) -> [f32; COLOR_CHANNELS] {
        [
            self.red.map(red),
            self.green.map(green),
            self.blue.map(blue),
        ]
    }
}

#[cfg(test)]
mod tests;
