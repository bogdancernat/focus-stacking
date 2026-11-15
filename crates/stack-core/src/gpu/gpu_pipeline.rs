//! The GPU stacking loop: decode each frame on the CPU, then measure and blend it on the GPU.

use std::time::Instant;

use wgpu::{CommandEncoderDescriptor, PollType};

use super::blur_pass::BlurPass;
use super::gpu_accumulator::GpuAccumulator;
use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::laplacian_pass::LaplacianPass;
use crate::grouping::{FocusStack, Frame};
use crate::job::{JobContext, Progress, Stage};
use crate::raster::{ImageSize, LinearImage};
use crate::stack::{
    AccumulateError, DecodeQueue, DecodedFrame, FocusSettings, StackError, StackOutput,
};

/// The GPU buffers a stack needs, allocated once for the first frame's size and
/// reused for every frame: about 1 GB for a 20 MP stack, however many frames it has.
struct StackBuffers {
    frame: GpuImage,
    sharpness: GpuScalarImage,
    blur_scratch: GpuScalarImage,
    accumulator: GpuAccumulator,
}

impl StackBuffers {
    fn new(gpu: &GpuContext, size: ImageSize, settings: &FocusSettings) -> Result<Self, GpuError> {
        Ok(Self {
            frame: GpuImage::zeroed(gpu, size, "frame")?,
            sharpness: GpuScalarImage::new(gpu, size, "sharpness")?,
            blur_scratch: GpuScalarImage::new(gpu, size, "blur scratch")?,
            accumulator: GpuAccumulator::new(gpu, size, settings)?,
        })
    }
}

/// The compiled shaders, shared by every frame.
struct Passes {
    laplacian: LaplacianPass,
    blur: BlurPass,
}

/// Stacks the frames of `stack` on the GPU, one at a time, without aligning them.
///
/// Gives the same result as [`stack_frames`](crate::stack_frames), the CPU reference,
/// up to float rounding. Frames are decoded on the CPU, the next two in the background
/// while the GPU measures the current frame's sharpness and blends its pixels.
/// Progress is reported once per frame, as [`Stage::Stacking`].
///
/// # Errors
///
/// Returns [`StackError`] when a frame cannot be decoded, its size differs from the
/// first frame's, the GPU fails or runs out of buffer space, the stack is empty,
/// or the job is cancelled.
pub fn stack_frames_on_gpu(
    gpu: &GpuContext,
    stack: &FocusStack,
    settings: &FocusSettings,
    job: &JobContext,
) -> Result<StackOutput, StackError> {
    let started = Instant::now();
    let total = stack.frames.len();
    let passes = Passes {
        laplacian: LaplacianPass::new(gpu),
        blur: BlurPass::new(gpu, settings.blur_sigma),
    };
    let mut buffers: Option<StackBuffers> = None;
    job.report(Progress::new(Stage::Stacking, 0, total));

    let mut decoded_frames = DecodeQueue::new(&stack.frames, job);
    for (index, frame) in stack.frames.iter().enumerate() {
        job.check_cancelled()?;
        let frame_started = Instant::now();
        let Some(decoded) = decoded_frames.next() else {
            break;
        };
        let DecodedFrame { image, decode_time } = decoded?;
        let waited = frame_started.elapsed();

        let buffers = match &mut buffers {
            Some(buffers) => buffers,
            None => buffers.insert(StackBuffers::new(gpu, image.size(), settings)?),
        };
        add_frame(gpu, &passes, buffers, frame, &image)?;
        // Free the decoded frame now, rather than holding 320 MB while the GPU works.
        drop(image);
        gpu.device()
            .poll(PollType::wait_indefinitely())
            .map_err(GpuError::Poll)?;

        tracing::info!(
            "frame {}/{total} {}: decoded in {decode_time:.0?} (waited {waited:.0?}), GPU in {:.0?}",
            index + 1,
            frame.path.display(),
            frame_started.elapsed() - waited
        );
        job.report(Progress::new(Stage::Stacking, index + 1, total));
    }

    let Some(buffers) = buffers else {
        return Err(StackError::NoFrames);
    };
    let output = buffers.accumulator.finish(gpu)?;
    tracing::info!(
        "stacked {total} frames on {} in {:.1?}",
        gpu.name(),
        started.elapsed()
    );
    Ok(output)
}

/// Uploads `image` and submits its sharpness measure and blend as one batch of GPU work.
fn add_frame(
    gpu: &GpuContext,
    passes: &Passes,
    buffers: &mut StackBuffers,
    frame: &Frame,
    image: &LinearImage,
) -> Result<(), StackError> {
    let size_error = |source| StackError::Accumulate {
        path: frame.path.clone(),
        source,
    };
    let expected = buffers.frame.size();
    if image.size() != expected {
        return Err(size_error(AccumulateError::SizeMismatch {
            expected,
            actual: image.size(),
        }));
    }
    buffers.frame.write(gpu, image);

    let mut encoder = gpu
        .device()
        .create_command_encoder(&CommandEncoderDescriptor {
            label: Some("stack frame"),
        });
    passes
        .laplacian
        .encode(gpu, &mut encoder, &buffers.frame, &buffers.sharpness);
    passes
        .blur
        .encode(gpu, &mut encoder, &buffers.sharpness, &buffers.blur_scratch);
    buffers
        .accumulator
        .encode_add(gpu, &mut encoder, &buffers.frame, &buffers.sharpness)
        .map_err(size_error)?;
    gpu.queue().submit([encoder.finish()]);
    Ok(())
}
