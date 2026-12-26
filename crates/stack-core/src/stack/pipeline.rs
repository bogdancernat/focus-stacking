//! The CPU stacking loop: decode each frame, measure its sharpness, blend it in.

use std::path::PathBuf;
use std::time::Instant;

use super::accumulator::{AccumulateError, Accumulator, StackOutput};
use super::focus_measure::{FocusMeasure, FocusSettings};
use crate::gpu::GpuError;
use crate::grouping::FocusStack;
use crate::job::{Cancelled, JobContext, Progress, Stage};
use crate::raw::{DecodeError, decode_raw};

/// Error returned when a stack cannot be stacked.
#[derive(Debug, thiserror::Error)]
pub enum StackError {
    /// A frame could not be decoded.
    #[error("cannot decode {path}")]
    Decode {
        /// The frame's RAW file.
        path: PathBuf,
        /// Why decoding failed. Boxed, because rawler's errors are large.
        #[source]
        source: Box<DecodeError>,
    },
    /// A frame could not be blended in, e.g. because its size differs from the first frame's.
    #[error("cannot stack {path}")]
    Accumulate {
        /// The frame's RAW file.
        path: PathBuf,
        /// Why blending failed.
        #[source]
        source: AccumulateError,
    },
    /// The stack has no frames.
    #[error("the stack has no frames")]
    NoFrames,
    /// After alignment, no pixel is covered by every frame, so there's nothing to crop to.
    #[error("the aligned frames share no common area")]
    NoCommonArea,
    /// A frame isn't one the result was stacked from.
    #[error("the result wasn't stacked from {path}")]
    NotStacked {
        /// The frame's RAW file.
        path: PathBuf,
    },
    /// The GPU failed, or the frames don't fit in its memory.
    #[error("GPU stacking failed")]
    Gpu(#[from] GpuError),
    /// The job was cancelled.
    #[error(transparent)]
    Cancelled(#[from] Cancelled),
}

/// Stacks the frames of `stack` on the CPU, one at a time, without aligning them.
///
/// Each frame is decoded, its sharpness measured with `settings`, and its pixels
/// blended into a weighted average. Only one frame is in memory at a time.
/// Progress is reported once per frame, as [`Stage::Stacking`].
///
/// # Errors
///
/// Returns [`StackError`] when a frame cannot be decoded, its size differs from
/// the first frame's, the stack is empty, or the job is cancelled.
pub fn stack_frames(
    stack: &FocusStack,
    settings: &FocusSettings,
    job: &JobContext,
) -> Result<StackOutput, StackError> {
    let started = Instant::now();
    let total = stack.frames.len();
    let mut measure = FocusMeasure::new(settings);
    let mut accumulator: Option<Accumulator> = None;
    job.report(Progress::new(Stage::Stacking, 0, total));

    for (index, frame) in stack.frames.iter().enumerate() {
        job.check_cancelled()?;
        let frame_started = Instant::now();
        let image = decode_raw(&frame.path).map_err(|source| StackError::Decode {
            path: frame.path.clone(),
            source: Box::new(source),
        })?;
        let decoded_in = frame_started.elapsed();

        let weights = measure.measure(&image);
        let accumulator = accumulator.get_or_insert_with(|| Accumulator::new(image.size()));
        accumulator
            .add(&image, weights)
            .map_err(|source| StackError::Accumulate {
                path: frame.path.clone(),
                source,
            })?;

        tracing::info!(
            "frame {}/{total} {}: decoded in {decoded_in:.0?}, measured and blended in {:.0?}",
            index + 1,
            frame.path.display(),
            frame_started.elapsed() - decoded_in
        );
        job.report(Progress::new(Stage::Stacking, index + 1, total));
    }

    let Some(accumulator) = accumulator else {
        return Err(StackError::NoFrames);
    };
    let output = accumulator
        .finish()
        .expect("the accumulator only exists once a frame was added to it");
    tracing::info!("stacked {total} frames in {:.1?}", started.elapsed());
    Ok(output)
}
