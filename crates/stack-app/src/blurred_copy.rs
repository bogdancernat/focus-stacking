//! A small, heavily blurred copy of a preview, framed by a transparent border.
//!
//! Glass panels draw it over the canvas and behind their tint, lined up with the image
//! they cover. Past the image's edge the copy fades out, so whichever canvas the
//! current theme paints shows there, and a theme switch needs no new copy.

use std::mem;

use eframe::egui::{Color32, ColorImage};
use stack_core::PreviewImage;

/// Longest edge of the copy, in texels, not counting its border.
/// Blurred this much, more texels would add no visible detail.
const LONG_EDGE: usize = 128;

/// Transparent texels on each side of the copy. Wider than the blur reaches, so the
/// outermost texels stay transparent and the texture's clamp-to-edge sampling shows
/// the canvas wherever a panel extends past the image.
pub const BORDER: u16 = 8;

/// Each texel averages this many samples per axis from its block of source pixels.
/// A few samples keep the copy cheap for a 20 MP preview; the blur hides the aliasing.
const SAMPLES_PER_AXIS: usize = 4;

/// Box blur passes. Three passes come close to a Gaussian.
const BLUR_PASSES: usize = 3;

/// Radius of each box blur pass, in texels. Three passes give a sigma of about
/// 2.4 texels, around 20 points when the image is fitted to the viewer.
const BLUR_RADIUS: usize = 2;

/// Bytes per preview pixel: red, green, blue and alpha.
const BYTES_PER_PIXEL: usize = 4;

/// Alpha of an opaque texel, on the same 0 to 255 scale as the color channels.
const OPAQUE: f32 = 255.0;

/// Red, green, blue and alpha, premultiplied, on a 0 to 255 scale. Blurring
/// premultiplied texels fades the image's edge into the transparent border evenly.
type Texel = [f32; 4];

/// Gamma-encoded texels, in the preview's own sRGB encoding: opaque over the image,
/// transparent over the border.
pub struct BlurredCopy {
    width: usize,
    height: usize,
    texels: Vec<Texel>,
}

impl BlurredCopy {
    /// Downsamples `preview` into a transparent frame and blurs the result.
    pub fn of(preview: &PreviewImage) -> Self {
        let mut copy = Self::downsampled(preview);
        copy.blur();
        copy
    }

    /// Size of the copy without its border, in texels.
    pub fn inner_size(&self) -> [usize; 2] {
        let border = 2 * usize::from(BORDER);
        [self.width - border, self.height - border]
    }

    /// The copy as an image, ready to upload.
    pub fn into_color_image(self) -> ColorImage {
        let to_u8 = |value: f32| value.round().clamp(0.0, 255.0) as u8;
        let pixels = self
            .texels
            .into_iter()
            .map(|[r, g, b, a]| {
                Color32::from_rgba_premultiplied(to_u8(r), to_u8(g), to_u8(b), to_u8(a))
            })
            .collect();
        ColorImage::new([self.width, self.height], pixels)
    }

    fn downsampled(preview: &PreviewImage) -> Self {
        let size = preview.size();
        let source = [to_usize(size.width), to_usize(size.height)];
        let long_edge = source[0].max(source[1]).max(1);
        let inner = source.map(|edge| (edge * LONG_EDGE / long_edge).clamp(1, edge.max(1)));
        let border = usize::from(BORDER);
        let mut copy = Self {
            width: inner[0] + 2 * border,
            height: inner[1] + 2 * border,
            texels: vec![[0.0; 4]; (inner[0] + 2 * border) * (inner[1] + 2 * border)],
        };
        // An empty preview leaves a transparent copy rather than indexing no pixels.
        if source[0] == 0 || source[1] == 0 {
            return copy;
        }
        for y in 0..inner[1] {
            for x in 0..inner[0] {
                let [r, g, b] = average_block(preview.pixels(), source, inner, [x, y]);
                copy.texels[(y + border) * copy.width + x + border] = [r, g, b, OPAQUE];
            }
        }
        copy
    }

    fn blur(&mut self) {
        let mut scratch = vec![[0.0; 4]; self.texels.len()];
        for _ in 0..BLUR_PASSES {
            for axis in [Axis::Horizontal, Axis::Vertical] {
                self.box_blur_into(axis, &mut scratch);
                mem::swap(&mut self.texels, &mut scratch);
            }
        }
    }

    /// One box blur pass along `axis`, clamped at the edges.
    fn box_blur_into(&self, axis: Axis, target: &mut [Texel]) {
        let taps = 2 * BLUR_RADIUS + 1;
        for y in 0..self.height {
            for x in 0..self.width {
                let mut sum: Texel = [0.0; 4];
                for tap in 0..taps {
                    let [tap_x, tap_y] = match axis {
                        Axis::Horizontal => [clamped_tap(x, tap, self.width), y],
                        Axis::Vertical => [x, clamped_tap(y, tap, self.height)],
                    };
                    let texel = self.texels[tap_y * self.width + tap_x];
                    for (total, value) in sum.iter_mut().zip(texel) {
                        *total += value;
                    }
                }
                target[y * self.width + x] = sum.map(|total| total / taps as f32);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Axis {
    Horizontal,
    Vertical,
}

/// The `tap`th neighbour of `position` in a blur window centred on it, kept inside `0..len`.
fn clamped_tap(position: usize, tap: usize, len: usize) -> usize {
    (position + tap).saturating_sub(BLUR_RADIUS).min(len - 1)
}

/// The mean RGB of a grid of samples in the block of `source` pixels under texel
/// `texel` of an `inner`-sized copy.
fn average_block(
    pixels: &[u8],
    source: [usize; 2],
    inner: [usize; 2],
    texel: [usize; 2],
) -> [f32; 3] {
    let mut sum = [0.0_f32; 3];
    for sample_y in 0..SAMPLES_PER_AXIS {
        let y = sample_position(texel[1], sample_y, source[1], inner[1]);
        for sample_x in 0..SAMPLES_PER_AXIS {
            let x = sample_position(texel[0], sample_x, source[0], inner[0]);
            let pixel = (y * source[0] + x) * BYTES_PER_PIXEL;
            for (total, &value) in sum.iter_mut().zip(&pixels[pixel..pixel + 3]) {
                *total += f32::from(value);
            }
        }
    }
    let count = (SAMPLES_PER_AXIS * SAMPLES_PER_AXIS) as f32;
    sum.map(|total| total / count)
}

/// Source coordinate of sample `sample` of texel `texel`, along an axis `source_len`
/// pixels long that the copy shrinks to `inner_len` texels. Samples sit at the centres
/// of equal slices of the texel's block, so they never reach past the last pixel.
fn sample_position(texel: usize, sample: usize, source_len: usize, inner_len: usize) -> usize {
    let slice = texel * SAMPLES_PER_AXIS + sample;
    (2 * slice + 1) * source_len / (2 * SAMPLES_PER_AXIS * inner_len)
}

fn to_usize(value: u32) -> usize {
    usize::try_from(value).expect("u32 always fits in usize on 64-bit targets")
}
