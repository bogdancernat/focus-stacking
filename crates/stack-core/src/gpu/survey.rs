//! The first pass over a stack: aligns every frame and finds where each is in focus.

use std::time::Instant;

use nalgebra::{Point2, Vector2};
use wgpu::{CommandEncoderDescriptor, PollType};

use super::blur_pass::BlurPass;
use super::depth_tracker::DepthTracker;
use super::focus_survey::FocusSurvey;
use super::frame_placer::FramePlacer;
use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_scalar_image::GpuScalarImage;
use super::laplacian_pass::LaplacianPass;
use crate::align::{Alignment, Homography, Motion, StackAligner, middle_out_order};
use crate::grouping::{FocusStack, Frame};
use crate::job::{JobContext, Progress, Stage};
use crate::raster::{ImageSize, LinearImage, PixelRect};
use crate::stack::{DecodeQueue, DecodedFrame, DepthMap, FocusGuide, StackError, StackSettings};

/// What the first pass finds out, for the second to fuse the frames with.
pub(crate) struct Survey {
    pub(crate) depth: DepthMap,
    pub(crate) guide: FocusGuide,
    /// Per frame of the stack, how the reference maps to it. `None` when frames are
    /// stacked as shot.
    pub(crate) reference_to_frame: Vec<Option<Homography>>,
    /// The area every frame covers, when aligning.
    pub(crate) crop: Option<PixelRect>,
    /// The frame buffers, handed on so the second pass needn't allocate its own.
    pub(crate) placer: FramePlacer,
}

/// What the pass keeps from the first frame on. For a 20 MP stack, about 1 GB on the
/// GPU, and 320 MB more when aligning.
struct Surveyor {
    /// `None` when frames are stacked as shot.
    aligner: Option<StackAligner>,
    placer: FramePlacer,
    laplacian: LaplacianPass,
    blur: BlurPass,
    sharpness: GpuScalarImage,
    blur_scratch: GpuScalarImage,
    depth: DepthTracker,
    focus: FocusSurvey,
}

impl Surveyor {
    /// Sets up for frames like `image`, frame `index`, which becomes the reference.
    fn new(
        gpu: &GpuContext,
        index: usize,
        image: &LinearImage,
        settings: &StackSettings,
    ) -> Result<Self, GpuError> {
        let size = image.size();
        Ok(Self {
            aligner: match settings.alignment {
                Alignment::Off => None,
                Alignment::Auto => Some(StackAligner::new(index, image)),
            },
            placer: FramePlacer::new(gpu, size)?,
            laplacian: LaplacianPass::new(gpu),
            blur: BlurPass::new(gpu, settings.focus.blur_sigma),
            sharpness: GpuScalarImage::new(gpu, size, "sharpness")?,
            blur_scratch: GpuScalarImage::new(gpu, size, "blur scratch")?,
            depth: DepthTracker::new(gpu, size, &settings.focus)?,
            focus: FocusSurvey::new(gpu, size)?,
        })
    }

    /// Submits measuring `image`, the stack's frame `index`, once it is warped by
    /// `reference_to_frame`. Doesn't wait for the GPU.
    fn measure(
        &mut self,
        gpu: &GpuContext,
        frame: &Frame,
        index: usize,
        image: &LinearImage,
        reference_to_frame: Option<&Homography>,
    ) -> Result<(), StackError> {
        let mut encoder = gpu
            .device()
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("survey frame"),
            });
        let placed =
            self.placer
                .encode_place(gpu, &mut encoder, frame, image, reference_to_frame)?;
        self.laplacian
            .encode(gpu, &mut encoder, placed, &self.sharpness);
        self.blur
            .encode(gpu, &mut encoder, &self.sharpness, &self.blur_scratch);
        let index = self
            .depth
            .encode_add(gpu, &mut encoder, index, &self.sharpness)
            .map_err(|source| StackError::Accumulate {
                path: frame.path.clone(),
                source,
            })?;
        self.focus.encode_add(gpu, &mut encoder, index, placed);
        gpu.queue().submit([encoder.finish()]);
        Ok(())
    }
}

/// Decodes the frames of `stack` from the middle outward, aligns them unless the
/// settings say not to, and measures where each is in focus. Progress is reported
/// once per frame, as [`Stage::Aligning`].
///
/// # Errors
///
/// Returns [`StackError`] when a frame cannot be decoded or differs in size, the GPU
/// fails, the stack is empty, the aligned frames share no area, or the job is cancelled.
pub(crate) fn survey_frames(
    gpu: &GpuContext,
    stack: &FocusStack,
    settings: &StackSettings,
    job: &JobContext,
) -> Result<Survey, StackError> {
    let total = stack.frames.len();
    let mut surveyor: Option<Surveyor> = None;
    let mut reference_to_frame: Vec<Option<Homography>> = Vec::new();
    reference_to_frame.resize_with(total, || None);
    job.report(Progress::new(Stage::Aligning, 0, total));

    let decoded_frames = DecodeQueue::new(&stack.frames, middle_out_order(total), job);
    for (decoded, done) in decoded_frames.zip(1..) {
        job.check_cancelled()?;
        let DecodedFrame {
            index,
            image,
            decode_time,
        } = decoded?;
        let frame = &stack.frames[index];
        let surveyor = match &mut surveyor {
            Some(surveyor) => surveyor,
            None => surveyor.insert(Surveyor::new(gpu, index, &image, settings)?),
        };
        let align_started = Instant::now();
        let motion = surveyor
            .aligner
            .as_mut()
            .map(|aligner| aligner.align(index, &image));
        let aligned = describe_alignment(motion, image.size(), align_started);

        let transform = motion.map(Motion::to_homography);
        surveyor.measure(gpu, frame, index, &image, transform.as_ref())?;
        reference_to_frame[index] = transform;
        // Free the decoded frame now, rather than holding 320 MB while the GPU works.
        drop(image);
        gpu.device()
            .poll(PollType::wait_indefinitely())
            .map_err(GpuError::Poll)?;
        tracing::info!(
            "surveyed frame {}/{total} {}: decoded in {decode_time:.0?}{aligned}",
            index + 1,
            frame.path.display(),
        );
        job.report(Progress::new(Stage::Aligning, done, total));
    }

    let Some(surveyor) = surveyor else {
        return Err(StackError::NoFrames);
    };
    let crop = match &surveyor.aligner {
        Some(aligner) => Some(aligner.common_pixels().ok_or(StackError::NoCommonArea)?),
        None => None,
    };
    Ok(Survey {
        depth: surveyor.depth.finish(gpu)?,
        guide: surveyor.focus.finish(gpu)?,
        reference_to_frame,
        crop,
        placer: surveyor.placer,
    })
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
