//! How much of the stacked image each frame supplied, judged by the depth map.

use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use super::depth_map::DepthMap;

/// Share of the depth map below which a frame counts as unused: 0.5 %, one pixel in
/// 200. A frame focused past the subject wins only scattered noise pixels, well
/// below this, while a frame that holds a thin slice of the subject stays above it.
const UNUSED_SHARE: f32 = 0.005;

/// For each stacked frame, the fraction of the depth map where it was the sharpest.
///
/// A hint, not a verdict: pyramid fusion takes detail per band, so an unused frame
/// can still add some coarse detail.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FrameShares(Vec<f32>);

impl FrameShares {
    /// Counts the pixels each frame of `depth` wins.
    pub fn of(depth: &DepthMap) -> Self {
        let frame_count = depth.frame_count();
        let counts = depth
            .sharpest_frames()
            .par_iter()
            .fold(
                || vec![0_u64; frame_count],
                |mut counts, &index| {
                    if let Some(count) = counts.get_mut(usize::from(index)) {
                        *count += 1;
                    }
                    counts
                },
            )
            .reduce(|| vec![0_u64; frame_count], add_counts);
        // At least 1, so an empty map gives shares of 0 rather than NaN.
        let pixel_count = depth.sharpest_frames().len().max(1) as f64;
        let shares = counts
            .into_iter()
            .map(|count| (count as f64 / pixel_count) as f32)
            .collect();
        Self(shares)
    }

    /// The share of the stacked frame at `index`, from 0 to 1, or `None` if there is
    /// no such frame.
    pub fn get(&self, index: usize) -> Option<f32> {
        self.0.get(index).copied()
    }

    /// Whether the stacked frame at `index` is sharpest in so little of the image that
    /// leaving it out would barely change the result. `false` if there is no such frame.
    pub fn is_unused(&self, index: usize) -> bool {
        self.get(index).is_some_and(|share| share < UNUSED_SHARE)
    }

    /// The unused stacked frames, by index, in order.
    pub fn unused(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.0.len()).filter(|&index| self.is_unused(index))
    }

    /// The largest share of any frame, or 0 if there are none.
    pub fn max_share(&self) -> f32 {
        self.0.iter().copied().fold(0.0, f32::max)
    }
}

fn add_counts(mut sum: Vec<u64>, counts: Vec<u64>) -> Vec<u64> {
    for (sum, count) in sum.iter_mut().zip(counts) {
        *sum += count;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::ImageSize;

    fn depth_map(sharpest: Vec<u16>, frame_count: usize) -> DepthMap {
        let width = u32::try_from(sharpest.len()).expect("a tiny test map");
        DepthMap::new(ImageSize::new(width, 1), frame_count, sharpest)
    }

    #[test]
    fn each_frame_gets_its_share_of_pixels() {
        let shares = FrameShares::of(&depth_map(vec![0, 1, 0, 0, 1], 3));

        assert_eq!(shares.get(0), Some(0.6));
        assert_eq!(shares.get(1), Some(0.4));
        assert_eq!(shares.get(2), Some(0.0));
        assert_eq!(shares.get(3), None);
        assert_eq!(shares.max_share(), 0.6);
    }

    #[test]
    fn frames_under_half_a_percent_are_unused() {
        // 1000 pixels: frame 1 wins 6 (0.6 %), frame 2 wins 4 (0.4 %), frame 3 none.
        let mut sharpest = vec![0_u16; 1000];
        sharpest[..6].fill(1);
        sharpest[6..10].fill(2);
        let shares = FrameShares::of(&depth_map(sharpest, 4));

        assert!(!shares.is_unused(0));
        assert!(!shares.is_unused(1));
        assert!(shares.is_unused(2));
        assert!(shares.is_unused(3));
        assert!(!shares.is_unused(4), "no such frame");
        assert_eq!(shares.unused().collect::<Vec<_>>(), [2, 3]);
    }
}
