//! The GPU stacking loop, in two passes over the frames: a survey that aligns them and
//! finds where each is in focus, then fusing them with that knowledge.
//!
//! Which frames belong at a pixel is only known once all have been seen, and a 20 MP
//! frame is too large to keep, so the second pass decodes every frame again.

use std::time::{Duration, Instant};

use wgpu::{CommandEncoderDescriptor, PollType};

use super::frame_gain::average_tone;
use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::pyramid_fusion::PyramidFusion;
use super::survey::{Survey, survey_frames};
use crate::align::{Homography, middle_out_order};
use crate::grouping::FocusStack;
use crate::job::{JobContext, Progress, Stage};
use crate::raster::{LinearImage, PixelRect};
use crate::stack::{
    AccumulateError, DecodeQueue, DecodedFrame, FramePlacement, FramePlacements, StackError,
    StackOutput, StackSettings,
};

/// Live results are sent at most this often: about twice a second, often enough to
/// watch sharpness spread without slowing stacking down.
const LIVE_RESULT_INTERVAL: Duration = Duration::from_millis(500);

/// Stacks the frames of `stack` on the GPU, one at a time, aligning them first
/// unless the settings' alignment is [`Alignment::Off`](crate::Alignment::Off).
///
/// The middle frame is the reference; frames are processed from it outward, so each
/// one's neighbour toward the reference was aligned before it. When aligning, the
/// result is cropped to the area every frame covers. Frames are decoded on the CPU,
/// the next two in the background, once per pass. Progress is reported once per frame:
/// as [`Stage::Aligning`] in the first pass, which aligns frames and finds where each
/// is in focus, then as [`Stage::Stacking`] in the second, which fuses them with
/// pyramid fusion. Without alignment, the depth map matches that of the CPU reference
/// [`stack_frames`](crate::stack_frames) up to float rounding.
///
/// When `on_live_result` is given, it receives a downscaled copy of the fusion so far,
/// in linear light, after a frame, at most every half second, on the calling thread.
/// It is uncropped, and the caller renders it for display as it likes.
///
/// # Errors
///
/// Returns [`StackError`] when a frame cannot be decoded, its size differs from the
/// reference's, the GPU fails or runs out of buffer space, the stack is empty, the
/// aligned frames share no area, or the job is cancelled.
pub fn stack_frames_on_gpu(
    gpu: &GpuContext,
    stack: &FocusStack,
    settings: &StackSettings,
    job: &JobContext,
    on_live_result: Option<&dyn Fn(&LinearImage)>,
) -> Result<StackOutput, StackError> {
    let started = Instant::now();
    let mut survey = survey_frames(gpu, stack, settings, job)?;
    let surveyed = started.elapsed();
    let fused = fuse_frames(gpu, stack, settings, &mut survey, job, on_live_result)?;
    tracing::info!(
        "stacked {} frames on {} in {:.1?}, of which the survey took {surveyed:.1?}",
        stack.frames.len(),
        gpu.name(),
        started.elapsed()
    );
    let size = fused.image.size();
    let whole = PixelRect::new(0, 0, size);
    let crop = survey.crop.unwrap_or(whole);
    let placements = FramePlacements {
        crop,
        frames: placements(survey.reference_to_frame, &fused.brightness),
    };
    let (mut image, mut depth) = (fused.image, survey.depth);
    if crop != whole {
        tracing::info!("cropped to the area every frame covers: {crop}");
        image = image.cropped(crop);
        depth = depth.cropped(crop);
    }
    Ok(StackOutput {
        image,
        depth,
        placements: Some(placements),
    })
}

/// Pairs each frame's transform, the identity if it wasn't aligned, with its brightness.
fn placements(
    reference_to_frame: Vec<Option<Homography>>,
    brightness: &[f32],
) -> Vec<FramePlacement> {
    reference_to_frame
        .into_iter()
        .zip(brightness)
        .map(|(transform, &brightness)| FramePlacement {
            reference_to_frame: transform.unwrap_or_default(),
            brightness,
        })
        .collect()
}

/// What the second pass makes.
struct Fused {
    /// The stacked image, uncropped, at the frames' average brightness.
    image: LinearImage,
    /// What each frame's light was scaled by to match the image, in the stack's order.
    brightness: Vec<f32>,
}

/// The second pass: decodes the frames again and fuses them as `survey` says, scaled
/// to their average brightness.
fn fuse_frames(
    gpu: &GpuContext,
    stack: &FocusStack,
    settings: &StackSettings,
    survey: &mut Survey,
    job: &JobContext,
    on_live_result: Option<&dyn Fn(&LinearImage)>,
) -> Result<Fused, StackError> {
    let total = stack.frames.len();
    let size = survey.placer.size();
    let mut fusion = PyramidFusion::new(gpu, size, settings.smoothing, &survey.guide)?;
    // Per frame of the stack. Frames arrive from the middle outward.
    let mut gains = vec![1.0; total];
    let mut last_live_result: Option<Instant> = None;
    job.report(Progress::new(Stage::Stacking, 0, total));

    // The same order as the survey, so the reference comes first and sets the brightness.
    let decoded_frames = DecodeQueue::new(&stack.frames, middle_out_order(total), job);
    for (decoded, done) in decoded_frames.zip(1..) {
        job.check_cancelled()?;
        let DecodedFrame { index, image, .. } = decoded?;
        let frame = &stack.frames[index];
        let frame_index = u16::try_from(index).map_err(|_| StackError::Accumulate {
            path: frame.path.clone(),
            source: AccumulateError::TooManyFrames {
                max: usize::from(u16::MAX),
            },
        })?;

        let gpu_started = Instant::now();
        let mut encoder = gpu
            .device()
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("fuse frame"),
            });
        let transform = survey.reference_to_frame[index].as_ref();
        let placed = survey
            .placer
            .encode_place(gpu, &mut encoder, frame, &image, transform)?;
        fusion.encode_add(gpu, &mut encoder, frame_index, placed);
        gpu.queue().submit([encoder.finish()]);
        // Free the decoded frame now, rather than holding 320 MB while the GPU works.
        drop(image);
        gpu.device()
            .poll(PollType::wait_indefinitely())
            .map_err(GpuError::Poll)?;
        let gain = fusion.last_gain(gpu)?;
        gains[index] = gain;
        tracing::info!(
            "fused frame {}/{total}: brightness ×{gain:.3}, GPU in {:.0?}",
            index + 1,
            gpu_started.elapsed()
        );
        job.report(Progress::new(Stage::Stacking, done, total));

        // The last frame's result follows right away, so it needs no live copy.
        let due = last_live_result.is_none_or(|sent| sent.elapsed() >= LIVE_RESULT_INTERVAL);
        if let Some(send) = on_live_result
            && due
            && done < total
        {
            match fusion.live_result(gpu) {
                Ok(linear) => send(&linear),
                Err(error) => tracing::warn!("cannot show the live result: {error}"),
            }
            last_live_result = Some(Instant::now());
        }
    }

    let mut image = fusion.finish(gpu)?;
    if let Some(tone) = average_tone(&gains) {
        tracing::info!("scaled the result ×{tone:.3} to the frames' average brightness");
        image.scale_color(tone);
        for gain in &mut gains {
            *gain *= tone;
        }
    }
    Ok(Fused {
        image,
        brightness: gains,
    })
}
