//! The luminance of a linear RGB pixel: how bright it looks, as one number.

/// Weights that turn linear RGB with sRGB primaries into luminance (ITU-R BT.709).
/// Matches `LUMINANCE_WEIGHTS` in `gpu/shaders/laplacian.wgsl`.
const LUMINANCE_WEIGHTS: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// The luminance of one pixel given as `[red, green, blue, ...]`; alpha is ignored.
pub(crate) fn luminance(pixel: &[f32]) -> f32 {
    pixel
        .iter()
        .zip(LUMINANCE_WEIGHTS)
        .map(|(value, weight)| value * weight)
        .sum()
}
