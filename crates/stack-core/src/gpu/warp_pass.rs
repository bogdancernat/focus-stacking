//! Warping a frame onto the reference's pixel grid on the GPU, with a mask of where it covers.

use bytemuck::{Pod, Zeroable};
use wgpu::CommandEncoder;

use super::gpu_context::GpuContext;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;
use crate::align::Homography;

/// The shader: bilinear sampling through a homography, plus a coverage mask.
const SHADER: &str = include_str!("shaders/warp.wgsl");

/// Matches `Params` in `warp.wgsl`. A WGSL `mat3x3<f32>` stores each column in
/// 16 bytes, so each column here has a padding fourth value. 64 bytes in all.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct WarpParams {
    reference_to_frame: [[f32; 4]; 3],
    width: u32,
    height: u32,
    _padding: [u32; 2],
}

/// Resamples frames onto the reference frame's pixel grid.
///
/// Create it once; the compiled shader is reused for every frame.
pub(crate) struct WarpPass {
    shader: ImageShader,
}

impl WarpPass {
    /// Compiles the shader.
    pub(crate) fn new(gpu: &GpuContext) -> Self {
        Self {
            shader: ImageShader::new(gpu, "warp", SHADER),
        }
    }

    /// Records the warp into `encoder`. For each pixel of `warped`, samples `frame`
    /// at the point `reference_to_frame` maps it to, and sets `valid` to 1.0 where
    /// that point lies inside `frame`, 0.0 where it doesn't.
    ///
    /// Coordinates are continuous, with pixel `(x, y)` centred at `(x + 0.5, y + 0.5)`.
    ///
    /// # Panics
    ///
    /// Panics if the three images differ in size, which is a bug in the caller.
    pub(crate) fn encode(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        frame: &GpuImage,
        reference_to_frame: &Homography,
        warped: &GpuImage,
        valid: &GpuScalarImage,
    ) {
        let size = frame.size();
        assert!(
            warped.size() == size && valid.size() == size,
            "the warped image and mask must match the frame size"
        );
        let params = WarpParams {
            reference_to_frame: shader_columns(reference_to_frame),
            width: size.width,
            height: size.height,
            _padding: [0; 2],
        };
        let buffers = [frame.buffer(), warped.buffer(), valid.buffer()];
        self.shader.encode(gpu, encoder, size, &params, &buffers);
    }
}

/// The homography's matrix as padded `f32` columns, the layout of a WGSL `mat3x3<f32>`.
fn shader_columns(homography: &Homography) -> [[f32; 4]; 3] {
    let matrix = homography.matrix();
    // f32 keeps about 0.001 px precision for coordinates up to 10,000 px.
    let column = |index: usize| {
        let column = matrix.column(index);
        [column[0] as f32, column[1] as f32, column[2] as f32, 0.0]
    };
    [column(0), column(1), column(2)]
}
