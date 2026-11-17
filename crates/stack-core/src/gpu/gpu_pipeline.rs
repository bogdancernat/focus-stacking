//! The GPU stacking loop: decode and align each frame on the CPU, then warp, measure
//! and blend it on the GPU.

use std::time::{Duration, Instant};

use nalgebra::{Point2, Vector2};
use wgpu::PollType;

use super::frame_gain::average_tone;
use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_stacker::GpuStacker;
use crate::align::{Alignment, Motion, StackAligner, middle_out_order};
use crate::grouping::FocusStack;
use crate::job::{JobContext, Progress, Stage};
use crate::raster::{ImageSize, LinearImage};
use crate::stack::{DecodeQueue, DecodedFrame, StackError, StackOutput, StackSettings};

/// Live results are sent at most this often: about twice a second, often enough to
/// watch sharpness spread without slowing stacking down.
const LIVE_RESULT_INTERVAL: Duration = Duration::from_millis(500);

/// What stacking keeps from the first frame on.
struct Stacking {
    stacker: GpuStacker,
    /// `None` when frames are stacked as shot.
    aligner: Option<StackAligner>,
    /// Each fused frame's gain, which matched its brightness to the reference's.
    gains: Vec<f32>,
}

impl Stacking {
    /// Sets up for frames like `image`, frame `index`, which becomes the reference.
    fn new(
        gpu: &GpuContext,
        index: usize,
        image: &LinearImage,
        settings: &StackSettings,
    ) -> Result<Self, GpuError> {
        let aligner = match settings.alignment {
            Alignment::Off => None,
            Alignment::Auto => Some(StackAligner::new(index, image)),
        };
        Ok(Self {
            stacker: GpuStacker::new(gpu, image.size(), settings)?,
            aligner,
            gains: Vec::new(),
        })
    }

    /// Reads the latest frame's gain back and keeps it. Returns the part of the
    /// frame's log line about it.
    fn note_gain(&mut self, gpu: &GpuContext) -> String {
        match self.stacker.last_gain(gpu) {
            Ok(gain) => {
                self.gains.push(gain);
                format!(", brightness ×{gain:.3}")
            }
            Err(error) => {
                tracing::warn!("cannot read the frame's gain back: {error}");
                String::new()
            }
        }
    }

    /// Reads the result back, at the frames' average brightness, and cropped to the
    /// area every frame covers when aligning.
    fn finish(self, gpu: &GpuContext) -> Result<StackOutput, StackError> {
        let mut output = self.stacker.finish(gpu)?;
        if let Some(tone) = average_tone(&self.gains) {
            tracing::info!("scaled the result ×{tone:.3} to the frames' average brightness");
            output.image.scale_color(tone);
        }
        let Some(aligner) = self.aligner else {
            return Ok(output);
        };
        let Some(crop) = aligner.common_pixels() else {
            return Err(StackError::NoCommonArea);
        };
        tracing::info!("cropped to the area every frame covers: {crop}");
        Ok(StackOutput {
            image: output.image.cropped(crop),
            depth: output.depth.cropped(crop),
        })
    }
}

/// Stacks the frames of `stack` on the GPU, one at a time, aligning them first
/// unless the settings' alignment is [`Alignment::Off`].
///
/// The middle frame is the reference; frames are processed from it outward, so each
/// one's neighbour toward the reference was aligned before it. When aligning, the
/// result is cropped to the area every frame covers. Frames are decoded on the CPU,
/// the next two in the background. Progress is reported once per frame, as
/// [`Stage::Stacking`]. Frames are fused with pyramid fusion. Without alignment, the
/// depth map matches that of the CPU reference [`stack_frames`](crate::stack_frames)
/// up to float rounding.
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
    let mut last_live_result: Option<Instant> = None;
    let total = stack.frames.len();
    let mut stacking: Option<Stacking> = None;
    job.report(Progress::new(Stage::Stacking, 0, total));

    let mut decoded_frames = DecodeQueue::new(&stack.frames, middle_out_order(total), job);
    for done in 1..=total {
        job.check_cancelled()?;
        let frame_started = Instant::now();
        let Some(decoded) = decoded_frames.next() else {
            break;
        };
        let DecodedFrame {
            index,
            image,
            decode_time,
        } = decoded?;
        let waited = frame_started.elapsed();
        let frame = &stack.frames[index];

        let stacking = match &mut stacking {
            Some(stacking) => stacking,
            None => stacking.insert(Stacking::new(gpu, index, &image, settings)?),
        };
        let align_started = Instant::now();
        let reference_to_frame = stacking
            .aligner
            .as_mut()
            .map(|aligner| aligner.align(index, &image));
        let aligned = describe_alignment(reference_to_frame, image.size(), align_started);

        let gpu_started = Instant::now();
        let warp = reference_to_frame.map(|transform| transform.to_homography());
        stacking
            .stacker
            .add_frame(gpu, frame, index, &image, warp.as_ref())?;
        // Free the decoded frame now, rather than holding 320 MB while the GPU works.
        drop(image);
        gpu.device()
            .poll(PollType::wait_indefinitely())
            .map_err(GpuError::Poll)?;
        let gpu_time = gpu_started.elapsed();
        let gain = stacking.note_gain(gpu);

        tracing::info!(
            "frame {}/{total} {}: decoded in {decode_time:.0?} (waited {waited:.0?}){aligned}{gain}, GPU in {gpu_time:.0?}",
            index + 1,
            frame.path.display(),
        );
        job.report(Progress::new(Stage::Stacking, done, total));

        // The last frame's result follows right away, so it needs no live copy.
        let due = last_live_result.is_none_or(|sent| sent.elapsed() >= LIVE_RESULT_INTERVAL);
        if let Some(send) = on_live_result
            && due
            && done < total
        {
            match stacking.stacker.live_result(gpu) {
                Ok(linear) => send(&linear),
                Err(error) => tracing::warn!("cannot show the live result: {error}"),
            }
            last_live_result = Some(Instant::now());
        }
    }

    let Some(stacking) = stacking else {
        return Err(StackError::NoFrames);
    };
    let output = stacking.finish(gpu)?;
    tracing::info!(
        "stacked {total} frames on {} in {:.1?}",
        gpu.name(),
        started.elapsed()
    );
    Ok(output)
}

/// The alignment part of a frame's log line: how long it took, and how the frame
/// sits relative to the reference. Empty when not aligning.
fn describe_alignment(motion: Option<Motion>, size: ImageSize, started: Instant) -> String {
    let Some(motion) = motion else {
        return String::new();
    };
    let took = started.elapsed();
    // Reported at the image centre: the shift there doesn't depend on the scale.
    let centre = Point2::new(f64::from(size.width) / 2.0, f64::from(size.height) / 2.0);
    let moved = motion
        .to_homography()
        .apply(centre)
        // A centre mapped to infinity shows as NaN; the warp then shows black.
        .map_or(Vector2::repeat(f64::NAN), |point| point - centre);
    let shape = match motion {
        Motion::Similarity(similarity) => format!(
            "scale {:.4}, rotation {:.3}°",
            similarity.scale(),
            similarity.angle().to_degrees()
        ),
        Motion::Homography(_) => "tilted, homography".to_owned(),
    };
    format!(
        ", aligned in {took:.0?} ({shape}, centre shift {:.1}, {:.1} px)",
        moved.x, moved.y
    )
}
