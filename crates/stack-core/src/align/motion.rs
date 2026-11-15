//! Choosing, per frame, between a similarity (tripod) and a homography (handheld).

use nalgebra::Point2;

use super::align_error::AlignError;
use super::gray_pyramid::GrayPyramid;
use super::homography::Homography;
use super::homography_estimation::estimate_homography;
use super::similarity::Similarity;
use super::similarity_estimation::estimate_similarity;
use crate::raster::ImageSize;

/// The homography probe stops at this pyramid level, a sixteenth of the alignment
/// size in area: enough to see a tilt, at a small fraction of a full estimate's cost.
const PROBE_LEVEL: usize = 2;

/// A homography whose image corners land within this many pixels of the similarity's
/// adds nothing visible, so the similarity, which is more stable, is kept.
/// In pixels of the alignment pyramid's level 0.
const TILT_THRESHOLD_PIXELS: f64 = 0.5;

/// How a frame sits relative to the reference: maps reference points onto the frame's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Motion {
    /// Scale, rotation and shift only: focus breathing on a tripod.
    Similarity(Similarity),
    /// Also a tilt: a handheld camera.
    Homography(Homography),
}

impl Motion {
    /// No motion: the reference itself.
    pub(crate) const NONE: Self = Self::Similarity(Similarity::IDENTITY);

    /// The motion as a homography, as the warp takes it.
    pub(crate) fn to_homography(self) -> Homography {
        match self {
            Self::Similarity(similarity) => similarity.to_homography(),
            Self::Homography(homography) => homography,
        }
    }

    /// The same motion in coordinates multiplied by `factor`.
    pub(crate) fn rescaled(self, factor: f64) -> Self {
        match self {
            Self::Similarity(similarity) => Self::Similarity(similarity.rescaled(factor)),
            Self::Homography(homography) => Self::Homography(homography.rescaled(factor)),
        }
    }

    /// This motion, then `step`, which may tilt.
    pub(crate) fn then_homography(self, step: &Homography) -> Self {
        Self::Homography(self.to_homography().then(step))
    }

    /// This motion, then `step`.
    pub(crate) fn then(self, step: &Similarity) -> Self {
        match self {
            Self::Similarity(similarity) => Self::Similarity(similarity.then(step)),
            Self::Homography(homography) => {
                Self::Homography(homography.then(&step.to_homography()))
            }
        }
    }
}

/// Refines `guess` against the reference with the simplest transform that fits.
///
/// Fits a similarity first, then probes for a tilt with a quick, coarse homography
/// estimate. Only a clear tilt gets the full homography; otherwise the similarity
/// stays, because its fewer parameters make it the steadier fit. A guess that is
/// already clearly tilted goes straight to the homography.
///
/// # Errors
///
/// Returns [`AlignError`] when the similarity, or a tilted guess's homography,
/// cannot be estimated.
pub(crate) fn estimate_motion(
    reference: &GrayPyramid,
    frame: &GrayPyramid,
    guess: &Motion,
) -> Result<Motion, AlignError> {
    let size = reference.levels()[0].size();
    let similarity_guess = match guess {
        Motion::Similarity(similarity) => *similarity,
        Motion::Homography(homography) => {
            let nearest = nearest_similarity(homography, size);
            if corner_gap(homography, &nearest.to_homography(), size) > TILT_THRESHOLD_PIXELS {
                return estimate_homography(reference, frame, homography, 0)
                    .map(Motion::Homography);
            }
            nearest
        }
    };
    let similarity = estimate_similarity(reference, frame, &similarity_guess)?;
    let flat = similarity.to_homography();
    let Ok(probe) = estimate_homography(reference, frame, &flat, PROBE_LEVEL) else {
        return Ok(Motion::Similarity(similarity));
    };
    if corner_gap(&probe, &flat, size) <= TILT_THRESHOLD_PIXELS {
        return Ok(Motion::Similarity(similarity));
    }
    match estimate_homography(reference, frame, &probe, 0) {
        Ok(homography) => Ok(Motion::Homography(homography)),
        Err(error) => {
            tracing::debug!("the frame looks tilted, but its homography failed ({error})");
            Ok(Motion::Similarity(similarity))
        }
    }
}

/// The similarity closest to `homography` over an image of `size`: the least-squares
/// fit to where it maps the image's corners and centre.
pub(crate) fn nearest_similarity(homography: &Homography, size: ImageSize) -> Similarity {
    let (width, height) = (f64::from(size.width), f64::from(size.height));
    let samples = [(0.0, 0.0), (width, 0.0), (0.0, height), (width, height)]
        .into_iter()
        .chain([(width / 2.0, height / 2.0)])
        .map(|(x, y)| Point2::new(x, y));
    let pairs: Vec<(Point2<f64>, Point2<f64>)> = samples
        .filter_map(|from| Some((from, homography.apply(from)?)))
        .collect();
    let count = pairs.len() as f64;
    if count == 0.0 {
        return Similarity::IDENTITY;
    }
    let from_centre = pairs
        .iter()
        .fold(Point2::origin(), |sum, (from, _)| sum + from.coords / count);
    let to_centre = pairs
        .iter()
        .fold(Point2::origin(), |sum, (_, to)| sum + to.coords / count);
    let (mut along, mut across, mut spread) = (0.0, 0.0, 0.0);
    for (from, to) in &pairs {
        let (p, q) = (from - from_centre, to - to_centre);
        along += p.x * q.x + p.y * q.y;
        across += p.x * q.y - p.y * q.x;
        spread += p.norm_squared();
    }
    if spread == 0.0 {
        return Similarity::IDENTITY;
    }
    let (a, b) = (along / spread, across / spread);
    let shift_x = to_centre.x - (a * from_centre.x - b * from_centre.y);
    let shift_y = to_centre.y - (b * from_centre.x + a * from_centre.y);
    Similarity::from_params([a, b, shift_x, shift_y])
}

/// How far apart two transforms put the image's corners, at most, in pixels.
pub(crate) fn corner_gap(first: &Homography, second: &Homography, size: ImageSize) -> f64 {
    let (width, height) = (f64::from(size.width), f64::from(size.height));
    [(0.0, 0.0), (width, 0.0), (0.0, height), (width, height)]
        .into_iter()
        .map(|(x, y)| {
            let corner = Point2::new(x, y);
            match (first.apply(corner), second.apply(corner)) {
                (Some(a), Some(b)) => (a - b).norm(),
                _ => f64::INFINITY,
            }
        })
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use nalgebra::{Matrix3, Vector2};

    use super::*;

    const SIZE: ImageSize = ImageSize::new(2600, 1950);

    #[test]
    fn the_nearest_similarity_of_a_similarity_is_itself() {
        let similarity = Similarity::new(1.02, 0.01, Vector2::new(3.0, -4.0));
        let nearest = nearest_similarity(&similarity.to_homography(), SIZE);
        assert!(corner_gap(&nearest.to_homography(), &similarity.to_homography(), SIZE) < 1e-9);
    }

    #[test]
    fn a_tilt_leaves_a_gap_to_its_nearest_similarity() {
        let tilt = Homography::from_matrix(Matrix3::new(
            1.0, 0.0, 0.0, //
            0.0, 1.0, 0.0, //
            1e-5, 0.0, 1.0,
        ));
        let nearest = nearest_similarity(&tilt, SIZE);
        assert!(corner_gap(&tilt, &nearest.to_homography(), SIZE) > TILT_THRESHOLD_PIXELS);
    }
}
