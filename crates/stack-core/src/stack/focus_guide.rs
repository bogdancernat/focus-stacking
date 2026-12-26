//! Which frame is in focus at each pixel, cleaned up to say which frames may
//! contribute there.

use super::scalar_map::ScalarMap;
use crate::raster::ImageSize;

/// A best frame that scores this many times the average frame is trusted not at all,
/// and one that scores [`TRUSTED_PROMINENCE`] times, fully. Noise stays below about 2.
/// Both are lower for stacks too short to reach them.
const DOUBTFUL_PROMINENCE: f32 = 2.0;

/// See [`DOUBTFUL_PROMINENCE`].
const TRUSTED_PROMINENCE: f32 = 4.0;

/// The least trust a sample gets, so a stack without any clear focus still gets a guide.
const MIN_TRUST: f32 = 1e-3;

/// Samples of at least this trust have a say in whether others are outliers.
const VOTING_TRUST: f32 = 0.3;

/// How far around a sample others vote on it: this many steps of [`VOTE_SPACING`] each way.
const VOTE_STEPS: i64 = 8;

/// Samples between votes: skipping some looks further for the same work.
const VOTE_SPACING: i64 = 3;

/// With fewer votes than this, a sample stands alone and isn't trusted.
const MIN_VOTES: usize = 12;

/// A sample more frames than this from its neighbours' median is an outlier, such as
/// the rim of a blurred highlight.
const MAX_DEVIATION: f32 = 4.0;

/// The frame in focus at one pixel, and how clearly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FocusSample {
    /// The index of the frame with the best focus score.
    pub(crate) frame: f32,
    /// Its score over the average frame's: 1 or more, or 0 without any score.
    pub(crate) prominence: f32,
}

/// Per pixel of a quarter-size image, the frame in focus, as an index that may lie
/// between two frames.
#[derive(Debug)]
pub(crate) struct FocusGuide(ScalarMap);

impl FocusGuide {
    /// Works the guide out from `samples` of a stack of `frame_count` frames, row by
    /// row for an image of `size`, a quarter of the frames' width and height.
    ///
    /// Outliers and samples without clear focus, such as smooth backgrounds, take over
    /// the frames around them.
    ///
    /// # Panics
    ///
    /// Panics if there isn't one sample per pixel, which is a bug in the caller.
    pub(crate) fn new(size: ImageSize, samples: &[FocusSample], frame_count: usize) -> Self {
        let frames = ScalarMap::new(size, samples.iter().map(|sample| sample.frame).collect());
        let trust = samples
            .iter()
            .map(|sample| trust(sample.prominence, frame_count))
            .collect();
        let trust = without_outliers(&frames, &ScalarMap::new(size, trust));
        Self(frames.filled_where_doubtful(&trust).median())
    }

    /// The guide at each of `sizes`, a pyramid's levels from full size up, of which the
    /// third, if any, is the guide's own size.
    pub(crate) fn at_sizes(&self, sizes: &[ImageSize]) -> Vec<ScalarMap> {
        sizes.iter().map(|&size| self.0.resampled(size)).collect()
    }
}

/// `trust`, lowered to the least for samples whose frame is far from those of the
/// trusted samples around them.
fn without_outliers(frames: &ScalarMap, trust: &ScalarMap) -> ScalarMap {
    ScalarMap::from_fn(trust.size(), |x, y| {
        let own = trust.at(x, y);
        if own <= MIN_TRUST {
            return own;
        }
        let mut votes = Vec::new();
        for dy in -VOTE_STEPS..=VOTE_STEPS {
            for dx in -VOTE_STEPS..=VOTE_STEPS {
                let (x, y) = (x + dx * VOTE_SPACING, y + dy * VOTE_SPACING);
                if trust.at(x, y) > VOTING_TRUST {
                    votes.push(frames.at(x, y));
                }
            }
        }
        if votes.len() < MIN_VOTES {
            return MIN_TRUST;
        }
        let middle = votes.len() / 2;
        let (_, median, _) = votes.select_nth_unstable_by(middle, f32::total_cmp);
        if (frames.at(x, y) - *median).abs() > MAX_DEVIATION {
            MIN_TRUST
        } else {
            own
        }
    })
}

/// How far to trust a sample of this `prominence`, from [`MIN_TRUST`] to 1.
fn trust(prominence: f32, frame_count: usize) -> f32 {
    // The most a frame can stand out is `frame_count` times, when it has all the score.
    let headroom = frame_count.saturating_sub(1) as f32;
    let doubtful = 1.0 + (headroom / 4.0).min(DOUBTFUL_PROMINENCE - 1.0);
    let trusted = 1.0 + (headroom * 0.75).min(TRUSTED_PROMINENCE - 1.0);
    if trusted <= doubtful {
        return 1.0;
    }
    ((prominence - doubtful) / (trusted - doubtful)).clamp(MIN_TRUST, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: ImageSize = ImageSize::new(80, 60);

    /// A guide from samples given by column and row, for 15 frames.
    fn guide(sample: impl Fn(usize, usize) -> (f32, f32)) -> FocusGuide {
        let samples: Vec<FocusSample> = (0..SIZE.pixel_count())
            .map(|index| sample(index % SIZE.row_len(), index / SIZE.row_len()))
            .map(|(frame, prominence)| FocusSample { frame, prominence })
            .collect();
        FocusGuide::new(SIZE, &samples, 15)
    }

    #[test]
    fn clear_focus_is_kept_on_both_sides_of_an_edge() {
        let guide = guide(|column, _| (if column < 40 { 2.0 } else { 12.0 }, 10.0));
        assert!((guide.0.at(10, 30) - 2.0).abs() < 0.01);
        assert!((guide.0.at(70, 30) - 12.0).abs() < 0.01);
    }

    #[test]
    fn unclear_samples_and_outliers_follow_their_surroundings() {
        let guide = guide(|column, row| match (column, row) {
            (30..50, _) => ((column % 14) as f32, 1.2),
            // A clear but wrong patch, like a blurred highlight's rim.
            (10..14, 20..24) => (14.0, 10.0),
            _ => (6.0, 10.0),
        });
        for column in 0..80 {
            let frame = guide.0.at(column, 22);
            assert!((frame - 6.0).abs() < 0.3, "column {column}: {frame}");
        }
    }

    #[test]
    fn every_pyramid_level_gets_a_guide_of_its_size() {
        let guide = guide(|_, _| (6.0, 10.0));
        let sizes = [(319, 237), (160, 119), (80, 60), (40, 30)]
            .map(|(width, height)| ImageSize::new(width, height));
        let levels = guide.at_sizes(&sizes);
        assert_eq!(levels.len(), sizes.len());
        for (level, size) in levels.iter().zip(sizes) {
            assert_eq!(level.size(), size);
            assert!(
                level
                    .values()
                    .iter()
                    .all(|frame| (frame - 6.0).abs() < 0.01)
            );
        }
    }

    #[test]
    fn short_stacks_can_still_be_trusted() {
        assert_eq!(trust(1.0, 1), 1.0);
        assert_eq!(trust(2.0, 2), 1.0);
        assert_eq!(trust(1.0, 2), MIN_TRUST);
        assert_eq!(trust(1.5, 15), MIN_TRUST);
    }
}
