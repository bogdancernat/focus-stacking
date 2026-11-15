//! Estimating the homography between two frames, coarse to fine, with ECC.
//!
//! Like the similarity estimate, but with eight parameters, because handheld frames
//! also tilt. Works in normalized coordinates: centred, with half the longer edge
//! as 1. The parameters then have similar sizes, which keeps the solve well
//! conditioned, and are the same on every pyramid level.

mod normalized;

use rayon::iter::{IndexedParallelIterator, ParallelIterator};
use rayon::slice::ParallelSlice;

use super::align_error::AlignError;
use super::ecc_sums::EccSums;
use super::gray_image::GrayImage;
use super::gray_pyramid::GrayPyramid;
use super::homography::Homography;
use normalized::{
    Normalization, Params, corner_movement, from_params, is_plausible, map_normalized, to_params,
};

/// Gauss-Newton steps per pyramid level, at most.
const MAX_ITERATIONS_PER_LEVEL: usize = 50;

/// A level is done once a step moves no image corner by more than this, in that level's pixels.
const CONVERGED_STEP_PIXELS: f64 = 0.002;

/// Fewest reference pixels, as a share of all, that must land inside the frame.
const MIN_OVERLAP: f64 = 0.25;

/// Finds the homography that maps each point of `reference` onto the matching point
/// of `frame`, refining `guess` from the smallest pyramid level down to
/// `finest_level`. Level 0 gives full precision; a coarser one is a quick probe.
///
/// Points are continuous coordinates on level 0, with pixel `(x, y)` centred at
/// `(x + 0.5, y + 0.5)`.
///
/// # Errors
///
/// Returns [`AlignError`] when the frames differ in size, barely overlap, look
/// unrelated or featureless, or the estimate diverges.
pub(crate) fn estimate_homography(
    reference: &GrayPyramid,
    frame: &GrayPyramid,
    guess: &Homography,
    finest_level: usize,
) -> Result<Homography, AlignError> {
    let (reference_size, frame_size) = (reference.levels()[0].size(), frame.levels()[0].size());
    if reference_size != frame_size {
        return Err(AlignError::SizeMismatch {
            reference: reference_size,
            frame: frame_size,
        });
    }
    let normalization = Normalization::of(reference_size);
    let level_count = reference.levels().len().min(frame.levels().len());
    let finest_level = finest_level.min(level_count - 1);
    let Some(mut params) = to_params(guess, normalization) else {
        return Err(AlignError::Diverged {
            level: level_count - 1,
        });
    };
    for level in (finest_level..level_count).rev() {
        params = refine_level(
            &reference.levels()[level],
            &frame.levels()[level],
            params,
            normalization.at_level(level),
            level,
        )?;
    }
    Ok(from_params(&params, normalization))
}

/// Runs ECC steps on one level until they stop moving the image corners.
fn refine_level(
    reference: &GrayImage,
    frame: &GrayImage,
    mut params: Params,
    normalization: Normalization,
    level: usize,
) -> Result<Params, AlignError> {
    let gradients = frame.gradients();
    let pixel_count = reference.size().pixel_count() as f64;
    for iteration in 1..=MAX_ITERATIONS_PER_LEVEL {
        let sums = gather_sums(reference, frame, &gradients, &params, normalization);
        if sums.count() < MIN_OVERLAP * pixel_count {
            return Err(AlignError::NoOverlap { level });
        }
        let previous = params;
        params += sums.step(level)?;
        if !params.iter().all(|value| value.is_finite()) || !is_plausible(&params) {
            return Err(AlignError::Diverged { level });
        }
        let moved = corner_movement(&previous, &params) * normalization.half_extent;
        if moved < CONVERGED_STEP_PIXELS {
            tracing::trace!("level {level}: homography converged after {iteration} ECC steps");
            break;
        }
    }
    Ok(params)
}

/// One pass over the reference: sums over the pixels that land inside the frame.
fn gather_sums(
    reference: &GrayImage,
    frame: &GrayImage,
    (gradient_x, gradient_y): &(GrayImage, GrayImage),
    params: &Params,
    normalization: Normalization,
) -> EccSums<8> {
    let width = reference.size().row_len();
    if width == 0 {
        return EccSums::zero();
    }
    let Normalization {
        centre,
        half_extent,
    } = normalization;
    reference
        .values()
        .par_chunks_exact(width)
        .enumerate()
        .map(|(y, row)| {
            let mut sums = EccSums::zero();
            let v = (y as f64 + 0.5 - centre.y) / half_extent;
            for (x, &reference_value) in row.iter().enumerate() {
                let u = (x as f64 + 0.5 - centre.x) / half_extent;
                let Some((mapped, w)) = map_normalized(params, u, v) else {
                    continue;
                };
                // The matching point in the frame, as pixel indices (centres at integers).
                let frame_x = mapped.x * half_extent + centre.x - 0.5;
                let frame_y = mapped.y * half_extent + centre.y - 0.5;
                let Some(frame_value) = frame.sample(frame_x, frame_y) else {
                    continue;
                };
                let gx = f64::from(gradient_x.sample(frame_x, frame_y).unwrap_or(0.0));
                let gy = f64::from(gradient_y.sample(frame_x, frame_y).unwrap_or(0.0));
                let (dx, dy) = (gx * half_extent / w, gy * half_extent / w);
                let perspective = -(dx * mapped.x + dy * mapped.y);
                // d(frame)/d(params) at this pixel.
                let jacobian = Params::from([
                    dx * u,
                    dx * v,
                    dx,
                    dy * u,
                    dy * v,
                    dy,
                    perspective * u,
                    perspective * v,
                ]);
                sums.add_pixel(jacobian, f64::from(reference_value), f64::from(frame_value));
            }
            sums
        })
        .reduce(EccSums::zero, |left, right| left + right)
}

#[cfg(test)]
mod tests;
