//! The mean of the frames' top pyramid levels, each pixel's taken over the frames
//! focused near it.

use bytemuck::{Pod, Zeroable};
use wgpu::{Buffer, CommandEncoder};

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;
use crate::raster::ImageSize;

/// Folds one frame's top level into the mean.
const SHADER: &str = include_str!("shaders/guided_top_mean.wgsl");

/// Matches `Params` in `guided_top_mean.wgsl`, padded to 16 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct TopMeanParams {
    width: u32,
    height: u32,
    frame_index: f32,
    _padding: u32,
}

/// One frame's top level, with what averaging it needs alongside.
pub(crate) struct FrameTop<'a> {
    pub(crate) top: &'a GpuImage,
    /// The frame's gain, a single value.
    pub(crate) gain: &'a GpuScalarImage,
    /// The frame in focus at each pixel, at the top level's size.
    pub(crate) guide: &'a Buffer,
    /// The frame's index in the stack.
    pub(crate) index: u16,
}

/// Averages the frames' top levels as frames arrive.
pub(crate) struct TopMean {
    shader: ImageShader,
    /// Σ weight per pixel.
    total_weight: GpuScalarImage,
}

impl TopMean {
    /// Compiles the shader and allocates the weights, for top levels of `top_size`.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the weights can't be allocated.
    pub(crate) fn new(gpu: &GpuContext, top_size: ImageSize) -> Result<Self, GpuError> {
        Ok(Self {
            shader: ImageShader::new(gpu, "guided top mean", SHADER),
            total_weight: GpuScalarImage::new(gpu, top_size, "top level weights")?,
        })
    }

    /// Records folding `frame` into `mean`.
    pub(crate) fn encode_add(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame: FrameTop<'_>,
        mean: &GpuImage,
    ) {
        let size = mean.size();
        let params = TopMeanParams {
            width: size.width,
            height: size.height,
            frame_index: f32::from(frame.index),
            _padding: 0,
        };
        let buffers = [
            frame.top.buffer(),
            frame.gain.buffer(),
            frame.guide,
            mean.buffer(),
            self.total_weight.buffer(),
        ];
        self.shader.encode(gpu, encoder, size, &params, &buffers);
    }
}
