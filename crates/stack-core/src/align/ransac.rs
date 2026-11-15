//! Fitting a homography to feature matches robustly, when many matches are wrong: RANSAC.
//!
//! Fischler and Bolles, 1981. Fits exact homographies to random groups of four
//! matches, keeps the one most matches agree with, then refits to all of those.

use super::features::PointMatch;
use super::homography::Homography;
use super::homography_fit::{MIN_MATCHES, fit_homography};

/// A match agrees with a homography when it lands within this many pixels of where
/// the homography maps it. Features sit on a quarter-size image, where a pixel is
/// two level-0 pixels, so this allows about one feature pixel of error.
const INLIER_DISTANCE: f64 = 2.5;

/// Fewest agreeing matches for a fit to count: well above the four any random
/// group fits exactly, so a chance fit to wrong matches is rejected.
const MIN_INLIERS: usize = 15;

/// Random groups tried, at most.
const MAX_ITERATIONS: usize = 2000;

/// Stop once a group of only inliers was drawn with this probability.
const CONFIDENCE: f64 = 0.999;

/// Seed of the group sampling, so runs give the same fit.
const SEED: u64 = 0x5AC_5EED;

/// A robust fit and how many matches agree with it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HomographyFit {
    pub(crate) homography: Homography,
    pub(crate) inliers: usize,
}

/// The homography that the most `matches` agree with, refit to all of them.
/// `None` when fewer than [`MIN_INLIERS`] agree on any homography.
pub(crate) fn ransac_homography(matches: &[PointMatch]) -> Option<HomographyFit> {
    if matches.len() < MIN_INLIERS {
        return None;
    }
    let mut random = SplitMix64(SEED);
    let mut best: Option<(Homography, usize)> = None;
    let mut needed = MAX_ITERATIONS;
    let mut iteration = 0;
    while iteration < needed {
        iteration += 1;
        let group = random.distinct_indices::<MIN_MATCHES>(matches.len());
        let Some(candidate) = fit_homography(&group.map(|index| matches[index])) else {
            continue;
        };
        let inliers = count_inliers(&candidate, matches);
        if best.is_none_or(|(_, most)| inliers > most) {
            best = Some((candidate, inliers));
            needed = needed.min(iterations_for(inliers, matches.len()));
        }
    }

    let (candidate, _) = best?;
    let inliers: Vec<PointMatch> = matches
        .iter()
        .copied()
        .filter(|point_match| agrees(&candidate, point_match))
        .collect();
    if inliers.len() < MIN_INLIERS {
        return None;
    }
    let homography = fit_homography(&inliers).unwrap_or(candidate);
    Some(HomographyFit {
        inliers: count_inliers(&homography, matches),
        homography,
    })
}

fn count_inliers(homography: &Homography, matches: &[PointMatch]) -> usize {
    matches
        .iter()
        .filter(|point_match| agrees(homography, point_match))
        .count()
}

fn agrees(homography: &Homography, point_match: &PointMatch) -> bool {
    homography
        .apply(point_match.from)
        .is_some_and(|mapped| (mapped - point_match.to).norm() < INLIER_DISTANCE)
}

/// Groups to draw so that one is all inliers with [`CONFIDENCE`], when `inliers`
/// of `total` matches are.
fn iterations_for(inliers: usize, total: usize) -> usize {
    let inlier_share = inliers as f64 / total as f64;
    let all_inliers = inlier_share.powi(MIN_MATCHES as i32);
    if all_inliers >= 1.0 {
        return 1;
    }
    let needed = (1.0 - CONFIDENCE).ln() / (1.0 - all_inliers).ln();
    if needed.is_finite() {
        // Rounded up, and within `1..=MAX_ITERATIONS` before the cast.
        needed.ceil().clamp(1.0, MAX_ITERATIONS as f64) as usize
    } else {
        MAX_ITERATIONS
    }
}

/// A small, fast, seedable random number generator: SplitMix64 (Steele et al., 2014).
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// `N` different indices below `len`, which must be at least `N`.
    fn distinct_indices<const N: usize>(&mut self, len: usize) -> [usize; N] {
        let mut indices = [0; N];
        let mut chosen = 0;
        while chosen < N {
            // The modulo bias is negligible for match counts far below 2⁶⁴.
            let index = (self.next() % len as u64) as usize;
            if !indices[..chosen].contains(&index) {
                indices[chosen] = index;
                chosen += 1;
            }
        }
        indices
    }
}

#[cfg(test)]
mod tests;
