//! Finds which frame is in focus at each pixel, in a way blurred highlights don't
//! fool, for the [`FocusGuide`]. The depth map, by contrast, shows plain sharpness.

use bytemuck::{Pod, Zeroable};
use wgpu::CommandEncoder;

use super::blur_pass::BlurPass;
use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;
use super::pyramid_pass::PyramidPass;
use crate::raster::{ImageSize, LinearImage};
use crate::stack::{FocusGuide, FocusSample};

/// Scores a frame's focus.
const SCORE_SHADER: &str = include_str!("shaders/focus_score.wgsl");

/// Keeps the best score per pixel.
const TRACK_SHADER: &str = include_str!("shaders/track_focus.wgsl");

/// Blur of the scores, in quarter-size pixels, so a pixel is judged with the texture
/// around it.
const SCORE_BLUR_SIGMA: f32 = 2.0;

/// Matches `Params` in `focus_score.wgsl`: 16 bytes, already uniform-aligned.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct ScoreParams {
    fine_width: u32,
    fine_height: u32,
    width: u32,
    height: u32,
}

/// Matches `Params` in `track_focus.wgsl`, padded to 16 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct TrackParams {
    width: u32,
    height: u32,
    frame_index: f32,
    _padding: u32,
}

/// Scores the focus of frames as they arrive, at a quarter of their width and height.
pub(crate) struct FocusSurvey {
    pyramid: PyramidPass,
    score: ImageShader,
    blur: BlurPass,
    track: ImageShader,
    /// The frame at half and at quarter size.
    half: GpuImage,
    quarter: GpuImage,
    scores: GpuScalarImage,
    blur_scratch: GpuScalarImage,
    /// Per pixel: the best frame's index, its score, and the sum of all scores.
    best: GpuImage,
    frame_count: usize,
}

impl FocusSurvey {
    /// Compiles the shaders and allocates the buffers for frames of `size`.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the buffers don't fit in GPU memory.
    pub(crate) fn new(gpu: &GpuContext, size: ImageSize) -> Result<Self, GpuError> {
        let half = size.halved();
        let quarter = half.halved();
        Ok(Self {
            pyramid: PyramidPass::new(gpu),
            score: ImageShader::new(gpu, "focus score", SCORE_SHADER),
            blur: BlurPass::new(gpu, SCORE_BLUR_SIGMA),
            track: ImageShader::new(gpu, "track focus", TRACK_SHADER),
            half: GpuImage::zeroed(gpu, half, "half-size frame")?,
            quarter: GpuImage::zeroed(gpu, quarter, "quarter-size frame")?,
            scores: GpuScalarImage::new(gpu, quarter, "focus scores")?,
            blur_scratch: GpuScalarImage::new(gpu, quarter, "focus blur scratch")?,
            best: GpuImage::zeroed(gpu, quarter, "best focus")?,
            frame_count: 0,
        })
    }

    /// Records scoring `frame`, the stack's frame `index`, and keeping it where it is
    /// the best so far.
    pub(crate) fn encode_add(
        &mut self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        index: u16,
        frame: &GpuImage,
    ) {
        self.frame_count += 1;
        self.pyramid.encode_reduce(gpu, encoder, frame, &self.half);
        self.pyramid
            .encode_reduce(gpu, encoder, &self.half, &self.quarter);

        let (fine, size) = (self.half.size(), self.quarter.size());
        let params = ScoreParams {
            fine_width: fine.width,
            fine_height: fine.height,
            width: size.width,
            height: size.height,
        };
        let buffers = [
            self.half.buffer(),
            self.quarter.buffer(),
            self.scores.buffer(),
        ];
        self.score.encode(gpu, encoder, size, &params, &buffers);
        self.blur
            .encode(gpu, encoder, &self.scores, &self.blur_scratch);

        let params = TrackParams {
            width: size.width,
            height: size.height,
            frame_index: f32::from(index),
            _padding: 0,
        };
        let buffers = [self.scores.buffer(), self.best.buffer()];
        self.track.encode(gpu, encoder, size, &params, &buffers);
    }

    /// Reads the best frames back and turns them into a guide. Blocks until done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while reading back.
    pub(crate) fn finish(self, gpu: &GpuContext) -> Result<FocusGuide, GpuError> {
        let best = self.best.read_back(gpu)?;
        let frame_count = self.frame_count as f32;
        let samples: Vec<FocusSample> = best
            .pixels()
            .as_chunks::<{ LinearImage::CHANNELS }>()
            .0
            .iter()
            .map(|pixel| FocusSample {
                frame: pixel[0],
                // No score at all means nothing stands out.
                prominence: if pixel[2] > 0.0 {
                    pixel[1] * frame_count / pixel[2]
                } else {
                    0.0
                },
            })
            .collect();
        Ok(FocusGuide::new(best.size(), &samples, self.frame_count))
    }
}
