//! Estimating the similarity between two frames, coarse to fine, with ECC.
//!
//! ECC (Evangelidis and Psarakis, 2008) maximizes the correlation between the
//! reference and the warped frame with Gauss-Newton steps. It ignores brightness
//! and contrast differences, and gives sub-pixel accuracy. The update follows
//! OpenCV's `findTransformECC`.

use std::ops::RangeInclusive;

use nalgebra::{Vector2, Vector4};
use rayon::iter::{IndexedParallelIterator, ParallelIterator};
use rayon::slice::ParallelSlice;

use super::align_error::AlignError;
use super::ecc_sums::{EccSums, ZeroMeanSums};
use super::gray_image::GrayImage;
use super::gray_pyramid::GrayPyramid;
use super::similarity::Similarity;

/// Gauss-Newton steps per pyramid level, at most. ECC usually converges in under 10.
const MAX_ITERATIONS_PER_LEVEL: usize = 50;

/// A level is done once a step moves no pixel by more than this, in that level's pixels.
const CONVERGED_STEP_PIXELS: f64 = 0.002;

/// Fewest reference pixels, as a share of all, that must land inside the frame.
const MIN_OVERLAP: f64 = 0.25;

/// Plausible scales between two frames of one stack. Focus breathing is a few percent.
const PLAUSIBLE_SCALES: RangeInclusive<f64> = 0.5..=2.0;

/// A similarity about the image centre `c`: `q = M·(p − c) + shift + c`.
///
/// Focus breathing scales about the centre, so this form keeps scale and shift
/// independent, which helps the estimate converge. `[a, b, shift x, shift y]`,
/// with the shift in the units of the level being worked on.
type CentredParams = Vector4<f64>;

/// Finds the similarity that maps each point of `reference` onto the matching point
/// of `frame`, refining `guess` from the smallest pyramid level to the largest.
///
/// Points are continuous coordinates on level 0, with pixel `(x, y)` centred at
/// `(x + 0.5, y + 0.5)`.
///
/// # Errors
///
/// Returns [`AlignError`] when the frames differ in size, barely overlap, look
/// unrelated or featureless, or the estimate diverges.
pub(crate) fn estimate_similarity(
    reference: &GrayPyramid,
    frame: &GrayPyramid,
    guess: &Similarity,
) -> Result<Similarity, AlignError> {
    let (reference_size, frame_size) = (reference.levels()[0].size(), frame.levels()[0].size());
    if reference_size != frame_size {
        return Err(AlignError::SizeMismatch {
            reference: reference_size,
            frame: frame_size,
        });
    }
    let centre = Vector2::new(
        f64::from(reference_size.width) / 2.0,
        f64::from(reference_size.height) / 2.0,
    );
    let mut params = to_centred(guess, centre);
    let level_count = reference.levels().len().min(frame.levels().len());
    for level in (0..level_count).rev() {
        let factor = f64::from(1_u32 << level);
        let mut level_params = params;
        level_params.fixed_rows_mut::<2>(2).unscale_mut(factor);
        let refined = refine_level(
            &reference.levels()[level],
            &frame.levels()[level],
            level_params,
            centre / factor,
            level,
        )?;
        params = refined;
        params.fixed_rows_mut::<2>(2).scale_mut(factor);
    }
    Ok(from_centred(params, centre))
}

/// Runs ECC steps on one level until they stop moving pixels.
fn refine_level(
    reference: &GrayImage,
    frame: &GrayImage,
    mut params: CentredParams,
    centre: Vector2<f64>,
    level: usize,
) -> Result<CentredParams, AlignError> {
    let gradients = frame.gradients();
    let size = reference.size();
    let pixel_count = size.pixel_count() as f64;
    let reach = f64::from(size.width).hypot(f64::from(size.height)) / 2.0;

    for iteration in 1..=MAX_ITERATIONS_PER_LEVEL {
        let sums = gather_sums(reference, frame, &gradients, &params, centre);
        if sums.count() < MIN_OVERLAP * pixel_count {
            return Err(AlignError::NoOverlap { level });
        }
        let step = ecc_step(&sums.zero_mean(), level)?;
        params += step;

        let scale = params[0].hypot(params[1]);
        if !params.iter().all(|value| value.is_finite()) || !PLAUSIBLE_SCALES.contains(&scale) {
            return Err(AlignError::Diverged { level });
        }
        // An upper bound on how far the step moved any pixel of this level.
        let moved = (step[0].abs() + step[1].abs()) * reach + step[2].hypot(step[3]);
        if moved < CONVERGED_STEP_PIXELS {
            tracing::trace!("level {level}: converged after {iteration} ECC steps");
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
    params: &CentredParams,
    centre: Vector2<f64>,
) -> EccSums {
    let width = reference.size().row_len();
    if width == 0 {
        return EccSums::zero();
    }
    let [a, b, shift_x, shift_y] = [params[0], params[1], params[2], params[3]];
    reference
        .values()
        .par_chunks_exact(width)
        .enumerate()
        .map(|(y, row)| {
            let mut sums = EccSums::zero();
            for (x, &reference_value) in row.iter().enumerate() {
                let (u, v) = (x as f64 + 0.5 - centre.x, y as f64 + 0.5 - centre.y);
                // The matching point in the frame, as pixel indices (centres at integers).
                let frame_x = a * u - b * v + shift_x + centre.x - 0.5;
                let frame_y = b * u + a * v + shift_y + centre.y - 0.5;
                let Some(frame_value) = frame.sample(frame_x, frame_y) else {
                    continue;
                };
                let gx = f64::from(gradient_x.sample(frame_x, frame_y).unwrap_or(0.0));
                let gy = f64::from(gradient_y.sample(frame_x, frame_y).unwrap_or(0.0));
                // d(frame)/d[a, b, shift x, shift y] at this pixel.
                let jacobian = Vector4::new(gx * u + gy * v, gy * u - gx * v, gx, gy);
                sums.add_pixel(jacobian, f64::from(reference_value), f64::from(frame_value));
            }
            sums
        })
        .reduce(EccSums::zero, |left, right| left + right)
}

/// The ECC parameter update for one iteration's sums.
fn ecc_step(sums: &ZeroMeanSums, level: usize) -> Result<CentredParams, AlignError> {
    let Some(hessian_inverse) = sums.hessian.try_inverse() else {
        return Err(AlignError::Featureless { level });
    };
    let projected_frame = hessian_inverse * sums.jacobian_frame;
    let numerator = sums.frame_squared - sums.jacobian_frame.dot(&projected_frame);
    let denominator = sums.reference_frame - sums.jacobian_reference.dot(&projected_frame);
    // A step would lower the correlation, so the frames don't match.
    if denominator.is_nan() || denominator <= 0.0 {
        return Err(AlignError::Uncorrelated { level });
    }
    let lambda = numerator / denominator;
    Ok(hessian_inverse * (sums.jacobian_reference * lambda - sums.jacobian_frame))
}

/// `M·p + t` as `M·(p − c) + shift + c`: `shift = t + M·c − c`.
fn to_centred(similarity: &Similarity, centre: Vector2<f64>) -> CentredParams {
    let [a, b, shift_x, shift_y] = similarity.params();
    let moved_centre = Vector2::new(a * centre.x - b * centre.y, b * centre.x + a * centre.y);
    let shift = Vector2::new(shift_x, shift_y) + moved_centre - centre;
    Vector4::new(a, b, shift.x, shift.y)
}

/// The inverse of [`to_centred`]: `t = shift − (M·c − c)`.
fn from_centred(params: CentredParams, centre: Vector2<f64>) -> Similarity {
    let (a, b) = (params[0], params[1]);
    let moved_centre = Vector2::new(a * centre.x - b * centre.y, b * centre.x + a * centre.y);
    let shift = Vector2::new(params[2], params[3]) - (moved_centre - centre);
    Similarity::from_params([a, b, shift.x, shift.y])
}

#[cfg(test)]
mod tests;
