//! The two steps every Laplacian pyramid is built from and rebuilt with:
//! REDUCE and EXPAND, after Burt and Adelson (1983).

use bytemuck::{Pod, Zeroable};
use wgpu::CommandEncoder;

use super::gpu_context::GpuContext;
use super::gpu_image::GpuImage;
use super::image_shader::ImageShader;

/// Blurs a level and halves it into the next level up.
const REDUCE_SHADER: &str = include_str!("shaders/pyramid_reduce.wgsl");

/// Upsamples a level and adds it, scaled, into the level below.
const EXPAND_SHADER: &str = include_str!("shaders/pyramid_expand_add.wgsl");

/// Matches `Params` in `pyramid_reduce.wgsl`: 16 bytes, already uniform-aligned.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct ReduceParams {
    fine_width: u32,
    fine_height: u32,
    coarse_width: u32,
    coarse_height: u32,
}

/// Matches `Params` in `pyramid_expand_add.wgsl`, padded to 32 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct ExpandParams {
    fine_width: u32,
    fine_height: u32,
    coarse_width: u32,
    coarse_height: u32,
    scale: f32,
    _padding: [u32; 3],
}

/// How an expanded level combines with the level below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Combine {
    /// Gaussian level minus the expanded level above: the level's detail.
    Subtract,
    /// Detail plus the expanded, already rebuilt level above: the Gaussian level again.
    Add,
}

impl Combine {
    fn scale(self) -> f32 {
        match self {
            Self::Subtract => -1.0,
            Self::Add => 1.0,
        }
    }
}

/// The compiled REDUCE and EXPAND shaders.
pub(crate) struct PyramidPass {
    reduce: ImageShader,
    expand: ImageShader,
}

impl PyramidPass {
    pub(crate) fn new(gpu: &GpuContext) -> Self {
        Self {
            reduce: ImageShader::new(gpu, "pyramid reduce", REDUCE_SHADER),
            expand: ImageShader::new(gpu, "pyramid expand", EXPAND_SHADER),
        }
    }

    /// Records blurring `fine` and halving it into `coarse`, the next level up.
    pub(crate) fn encode_reduce(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        fine: &GpuImage,
        coarse: &GpuImage,
    ) {
        let params = ReduceParams {
            fine_width: fine.size().width,
            fine_height: fine.size().height,
            coarse_width: coarse.size().width,
            coarse_height: coarse.size().height,
        };
        let buffers = [fine.buffer(), coarse.buffer()];
        self.reduce
            .encode(gpu, encoder, coarse.size(), &params, &buffers);
    }

    /// Records expanding `coarse` to the size of `fine`, the level below, and
    /// combining it into `fine` in place.
    pub(crate) fn encode_expand(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        coarse: &GpuImage,
        fine: &GpuImage,
        combine: Combine,
    ) {
        let params = ExpandParams {
            fine_width: fine.size().width,
            fine_height: fine.size().height,
            coarse_width: coarse.size().width,
            coarse_height: coarse.size().height,
            scale: combine.scale(),
            _padding: [0; 3],
        };
        let buffers = [coarse.buffer(), fine.buffer()];
        self.expand
            .encode(gpu, encoder, fine.size(), &params, &buffers);
    }
}
