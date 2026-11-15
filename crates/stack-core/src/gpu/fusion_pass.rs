//! The two shaders that fuse one frame's pyramid into the stack's: picking the
//! strongest detail per detail level, and averaging the tops.

use bytemuck::{Pod, Zeroable};
use wgpu::CommandEncoder;

use super::gpu_context::GpuContext;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;

/// Keeps, per pixel, the detail of the frame with the most of it.
const SELECT_SHADER: &str = include_str!("shaders/pyramid_select.wgsl");

/// Averages the frames' top levels.
const MEAN_SHADER: &str = include_str!("shaders/running_mean.wgsl");

/// Matches `Params` in `pyramid_select.wgsl`, padded to 16 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct SelectParams {
    width: u32,
    height: u32,
    _padding: [u32; 2],
}

/// Matches `Params` in `running_mean.wgsl`, padded to 16 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct MeanParams {
    width: u32,
    height: u32,
    frame_count: u32,
    _padding: u32,
}

/// The compiled select and mean shaders.
pub(crate) struct FusionPass {
    select: ImageShader,
    mean: ImageShader,
}

impl FusionPass {
    pub(crate) fn new(gpu: &GpuContext) -> Self {
        Self {
            select: ImageShader::new(gpu, "pyramid select", SELECT_SHADER),
            mean: ImageShader::new(gpu, "running mean", MEAN_SHADER),
        }
    }

    /// Records keeping `frame_level`'s detail in `fused_level` wherever it is stronger
    /// than the `strongest` so far, and updating `strongest` there.
    pub(crate) fn encode_select(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame_level: &GpuImage,
        fused_level: &GpuImage,
        strongest: &GpuScalarImage,
    ) {
        let size = fused_level.size();
        let params = SelectParams {
            width: size.width,
            height: size.height,
            _padding: [0; 2],
        };
        let buffers = [
            frame_level.buffer(),
            fused_level.buffer(),
            strongest.buffer(),
        ];
        self.select.encode(gpu, encoder, size, &params, &buffers);
    }

    /// Records folding `frame_top` into `mean`, the mean of the frames' tops, which
    /// counts `frame_count` frames with this one.
    pub(crate) fn encode_mean(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame_top: &GpuImage,
        mean: &GpuImage,
        frame_count: u32,
    ) {
        let size = mean.size();
        let params = MeanParams {
            width: size.width,
            height: size.height,
            frame_count,
            _padding: 0,
        };
        let buffers = [frame_top.buffer(), mean.buffer()];
        self.mean.encode(gpu, encoder, size, &params, &buffers);
    }
}
