//! The shaders that fuse one frame's pyramid into the stack's: picking the strongest
//! detail, or blending it as a soft maximum, per detail level, and averaging the tops.
//! Each scales the frame by its gain, so its brightness matches the reference's.

use bytemuck::{Pod, Zeroable};
use wgpu::CommandEncoder;

use super::gpu_context::GpuContext;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;

/// Keeps, per pixel, the detail of the frame with the most of it.
const SELECT_SHADER: &str = include_str!("shaders/pyramid_select.wgsl");

/// Blends each frame's detail in, weighted by a high power of its strength.
const BLEND_SHADER: &str = include_str!("shaders/pyramid_blend.wgsl");

/// Turns blended sums into detail.
const DIVIDE_SHADER: &str = include_str!("shaders/divide_by_weight.wgsl");

/// Averages the frames' top levels.
const MEAN_SHADER: &str = include_str!("shaders/running_mean.wgsl");

/// Matches `Params` in `pyramid_select.wgsl`: 16 bytes, already uniform-aligned.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct SelectParams {
    width: u32,
    height: u32,
    coarse_width: u32,
    coarse_height: u32,
}

/// Matches `Params` in `pyramid_blend.wgsl`, padded to 32 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct BlendParams {
    width: u32,
    height: u32,
    coarse_width: u32,
    coarse_height: u32,
    power: f32,
    _padding: [u32; 3],
}

/// Matches `Params` in `divide_by_weight.wgsl`, padded to 16 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct DivideParams {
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

/// One detail level of a frame's pyramid, with what fusing it needs alongside.
pub(crate) struct FrameLevel<'a> {
    /// The frame's detail at this level.
    pub(crate) detail: &'a GpuImage,
    /// The frame's next coarser Gaussian level, which the detail was taken from:
    /// the local brightness the detail's contrast is measured against.
    pub(crate) coarse: &'a GpuImage,
    /// The frame's gain, a single value.
    pub(crate) gain: &'a GpuScalarImage,
}

/// The running sums of a detail level fused as a soft maximum.
pub(crate) struct BlendSums<'a> {
    /// Σ weight × detail per pixel.
    pub(crate) weighted_sum: &'a GpuImage,
    /// Σ weight per pixel, relative to the strongest frame, which weighs 1.
    pub(crate) total_weight: &'a GpuScalarImage,
    /// The strongest detail so far per pixel, which the weights are relative to.
    pub(crate) strongest: &'a GpuScalarImage,
}

/// The compiled fusion shaders.
pub(crate) struct FusionPass {
    select: ImageShader,
    blend: ImageShader,
    divide: ImageShader,
    mean: ImageShader,
}

impl FusionPass {
    pub(crate) fn new(gpu: &GpuContext) -> Self {
        Self {
            select: ImageShader::new(gpu, "pyramid select", SELECT_SHADER),
            blend: ImageShader::new(gpu, "pyramid blend", BLEND_SHADER),
            divide: ImageShader::new(gpu, "divide by weight", DIVIDE_SHADER),
            mean: ImageShader::new(gpu, "running mean", MEAN_SHADER),
        }
    }

    /// Records keeping `frame`'s detail in `fused_level` wherever its contrast is
    /// stronger than the `strongest` so far, and updating `strongest` there.
    pub(crate) fn encode_select(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame: FrameLevel<'_>,
        fused_level: &GpuImage,
        strongest: &GpuScalarImage,
    ) {
        let size = fused_level.size();
        let coarse = frame.coarse.size();
        let params = SelectParams {
            width: size.width,
            height: size.height,
            coarse_width: coarse.width,
            coarse_height: coarse.height,
        };
        let buffers = [
            frame.detail.buffer(),
            frame.coarse.buffer(),
            frame.gain.buffer(),
            fused_level.buffer(),
            strongest.buffer(),
        ];
        self.select.encode(gpu, encoder, size, &params, &buffers);
    }

    /// Records blending `frame`'s detail into `weighted_sum` and `total_weight`,
    /// weighted by its contrast relative to the `strongest` so far, raised to `power`.
    pub(crate) fn encode_blend(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame: FrameLevel<'_>,
        sums: BlendSums<'_>,
        power: f32,
    ) {
        let size = sums.weighted_sum.size();
        let coarse = frame.coarse.size();
        let params = BlendParams {
            width: size.width,
            height: size.height,
            coarse_width: coarse.width,
            coarse_height: coarse.height,
            power,
            _padding: [0; 3],
        };
        let buffers = [
            frame.detail.buffer(),
            frame.coarse.buffer(),
            frame.gain.buffer(),
            sums.weighted_sum.buffer(),
            sums.total_weight.buffer(),
            sums.strongest.buffer(),
        ];
        self.blend.encode(gpu, encoder, size, &params, &buffers);
    }

    /// Records dividing `weighted_sum` by `total_weight` in place, giving the blended detail.
    pub(crate) fn encode_divide(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        weighted_sum: &GpuImage,
        total_weight: &GpuScalarImage,
    ) {
        let size = weighted_sum.size();
        let params = DivideParams {
            width: size.width,
            height: size.height,
            _padding: [0; 2],
        };
        let buffers = [weighted_sum.buffer(), total_weight.buffer()];
        self.divide.encode(gpu, encoder, size, &params, &buffers);
    }

    /// Records folding `frame_top`, scaled by `gain`, into `mean`, the mean of the
    /// frames' tops, which counts `frame_count` frames with this one.
    pub(crate) fn encode_mean(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame_top: &GpuImage,
        gain: &GpuScalarImage,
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
        let buffers = [frame_top.buffer(), gain.buffer(), mean.buffer()];
        self.mean.encode(gpu, encoder, size, &params, &buffers);
    }
}
