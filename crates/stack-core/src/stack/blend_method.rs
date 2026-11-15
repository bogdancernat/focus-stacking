//! How the frames' pixels are combined into the stacked image.

/// How frames are blended into the stacked image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BlendMethod {
    /// Pyramid fusion: each frame is split into bands of detail, from fine to coarse,
    /// and each band keeps the frame with the strongest detail at each pixel. In-focus
    /// edges stay crisp, without the blurred outline the weighted average leaves.
    #[default]
    Pyramid,
    /// A per-pixel average weighted by each frame's sharpness. Smooth and low in noise,
    /// but blurred frames bleed into the background around in-focus edges as a halo.
    WeightedAverage,
}
