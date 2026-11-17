//! Each frame's gain: how much to scale it so its overall brightness matches the
//! reference frame's, the first one fused.

use bytemuck::{Pod, Zeroable};
use wgpu::CommandEncoder;

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;
use super::read_back::read_buffer;
use crate::raster::ImageSize;

/// Compares a frame's top pyramid level with the reference's.
const SHADER: &str = include_str!("shaders/frame_gain.wgsl");

/// The gain shader does all its work in one invocation, so it runs over one pixel.
const ONE_PIXEL: ImageSize = ImageSize::new(1, 1);

/// Matches `Params` in `frame_gain.wgsl`, padded to 16 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct GainParams {
    width: u32,
    height: u32,
    _padding: [u32; 2],
}

/// How much to scale a stack whose frames were scaled by `gains` to the reference's
/// brightness, so it ends up at the frames' average brightness instead. `None` without
/// gains.
///
/// A frame scaled by gain g was 1/g as bright as the reference, so the frames' average
/// is the mean of 1/g. Without this, one dim or bright reference frame would set the
/// whole result's tone.
pub(crate) fn average_tone(gains: &[f32]) -> Option<f32> {
    if gains.is_empty() {
        return None;
    }
    let sum: f32 = gains.iter().map(|gain| gain.recip()).sum();
    Some(sum / gains.len() as f32)
}

/// Works out each frame's gain on the GPU, from its top pyramid level.
pub(crate) struct FrameGain {
    shader: ImageShader,
    /// A copy of the reference frame's top level.
    reference_top: GpuImage,
    /// The latest frame's gain: a single value, which the fusion shaders read.
    gain: GpuScalarImage,
}

impl FrameGain {
    /// Compiles the shader and allocates its buffers, for top levels of `top_size`.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when a buffer can't be allocated.
    pub(crate) fn new(gpu: &GpuContext, top_size: ImageSize) -> Result<Self, GpuError> {
        Ok(Self {
            shader: ImageShader::new(gpu, "frame gain", SHADER),
            reference_top: GpuImage::zeroed(gpu, top_size, "reference top level")?,
            gain: GpuScalarImage::new(gpu, ONE_PIXEL, "frame gain")?,
        })
    }

    /// Records keeping `top` as the reference frame's top level.
    pub(crate) fn encode_set_reference(&self, encoder: &mut CommandEncoder, top: &GpuImage) {
        top.encode_copy_to(encoder, &self.reference_top);
    }

    /// Records working out the gain of the frame whose top level is `top`. The
    /// reference frame itself gets a gain of exactly 1.
    pub(crate) fn encode(&self, gpu: &GpuContext, encoder: &mut CommandEncoder, top: &GpuImage) {
        let size = top.size();
        let params = GainParams {
            width: size.width,
            height: size.height,
            _padding: [0; 2],
        };
        let buffers = [
            top.buffer(),
            self.reference_top.buffer(),
            self.gain.buffer(),
        ];
        self.shader
            .encode(gpu, encoder, ONE_PIXEL, &params, &buffers);
    }

    /// The latest frame's gain, on the GPU.
    pub(crate) fn value(&self) -> &GpuScalarImage {
        &self.gain
    }

    /// Reads the latest frame's gain back, for the log. Blocks until the GPU is done.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the GPU fails while reading back.
    pub(crate) fn read_back(&self, gpu: &GpuContext) -> Result<f32, GpuError> {
        let values: Vec<f32> = read_buffer(gpu, self.gain.buffer())?;
        // The buffer holds at least the one value it was made for.
        Ok(values.first().copied().unwrap_or(1.0))
    }
}
