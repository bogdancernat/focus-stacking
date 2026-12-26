//! Placing one frame of a finished stack on its result, to retouch the result from.

use std::time::Instant;

use wgpu::CommandEncoderDescriptor;

use super::frame_placer::FramePlacer;
use super::gpu_context::GpuContext;
use crate::grouping::Frame;
use crate::job::JobContext;
use crate::raster::LinearImage;
use crate::raw::decode_raw;
use crate::stack::{FramePlacements, StackError};

/// Decodes `frame` and lines it up with the result that `placements` came with: the
/// image returned has the result's size and brightness, and shows the same thing at
/// each pixel, as sharp or blurred as in that frame.
///
/// `index` is the frame's position among the stacked frames, as the depth map numbers
/// them.
///
/// # Errors
///
/// Returns [`StackError`] when the frame cannot be decoded, isn't one the result was
/// stacked from, the GPU fails, or the job is cancelled.
pub fn place_frame_on_gpu(
    gpu: &GpuContext,
    frame: &Frame,
    index: usize,
    placements: &FramePlacements,
    job: &JobContext,
) -> Result<LinearImage, StackError> {
    let started = Instant::now();
    let not_stacked = || StackError::NotStacked {
        path: frame.path.clone(),
    };
    let placement = placements.frames.get(index).ok_or_else(not_stacked)?;
    job.check_cancelled()?;
    let decoded = decode_raw(&frame.path).map_err(|source| StackError::Decode {
        path: frame.path.clone(),
        source: Box::new(source),
    })?;
    let size = decoded.size();
    if !placements.crop.fits_in(size) {
        return Err(not_stacked());
    }
    job.check_cancelled()?;

    let mut placer = FramePlacer::new(gpu, size)?;
    let mut encoder = gpu
        .device()
        .create_command_encoder(&CommandEncoderDescriptor {
            label: Some("place frame"),
        });
    let transform = Some(&placement.reference_to_frame);
    let placed = placer.encode_place(gpu, &mut encoder, frame, &decoded, transform)?;
    // Free the decoded frame now: reading the placed one back takes as much again.
    drop(decoded);
    gpu.queue().submit([encoder.finish()]);
    let mut image = placed.read_back(gpu)?;
    image.scale_color(placement.brightness);
    tracing::info!(
        "placed {} on the result in {:.0?}",
        frame.path.display(),
        started.elapsed()
    );
    Ok(image.cropped(placements.crop))
}
