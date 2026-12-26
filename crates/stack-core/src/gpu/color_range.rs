//! Keeps the stacked image within the colours its frames show.
//!
//! Pyramid fusion takes each band of detail from a different frame, and such bands
//! needn't add up to a colour any frame has. Beside a bright highlight the sum can fall
//! below black in red and blue but not in green, which shows as a green or black
//! smudge. No frame that is in focus there has it, so clamping to their range removes it.

use bytemuck::{Pod, Zeroable};
use wgpu::{Buffer, CommandEncoder};

use super::gpu_context::GpuContext;
use super::gpu_error::GpuError;
use super::gpu_image::GpuImage;
use super::gpu_scalar_image::GpuScalarImage;
use super::image_shader::ImageShader;
use crate::raster::ImageSize;

/// Widens the range by one frame's colours.
const TRACK_SHADER: &str = include_str!("shaders/track_range.wgsl");

/// Clamps an image to the range.
const CLAMP_SHADER: &str = include_str!("shaders/clamp_to_range.wgsl");

/// Matches `Params` in `track_range.wgsl`, padded to 32 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct TrackParams {
    full_width: u32,
    full_height: u32,
    width: u32,
    height: u32,
    frame_index: f32,
    _padding: [u32; 3],
}

/// Matches `Params` in `clamp_to_range.wgsl`, padded to 16 bytes for the uniform buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct ClampParams {
    full_width: u32,
    full_height: u32,
    width: u32,
    _padding: u32,
}

/// The darkest and brightest value of each channel among the frames focused near each
/// pixel, and of its share of the colour, at half size: 320 MB for 20 MP frames.
pub(crate) struct ColorRange {
    track: ImageShader,
    clamp: ImageShader,
    lowest: GpuImage,
    highest: GpuImage,
    lowest_share: GpuImage,
    highest_share: GpuImage,
}

impl ColorRange {
    /// Compiles the shaders and allocates the range for frames of `size`.
    ///
    /// # Errors
    ///
    /// Returns [`GpuError`] when the range doesn't fit in GPU memory.
    pub(crate) fn new(gpu: &GpuContext, size: ImageSize) -> Result<Self, GpuError> {
        let half = size.halved();
        Ok(Self {
            track: ImageShader::new(gpu, "track colour range", TRACK_SHADER),
            clamp: ImageShader::new(gpu, "clamp to colour range", CLAMP_SHADER),
            lowest: GpuImage::zeroed(gpu, half, "lowest colours")?,
            highest: GpuImage::zeroed(gpu, half, "highest colours")?,
            lowest_share: GpuImage::zeroed(gpu, half, "lowest shares")?,
            highest_share: GpuImage::zeroed(gpu, half, "highest shares")?,
        })
    }

    /// Records widening the range by `frame`, the stack's frame `index`, scaled by
    /// `gain`. `guide` holds the frame in focus at each half-size pixel.
    pub(crate) fn encode_add(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        index: u16,
        frame: &GpuImage,
        gain: &GpuScalarImage,
        guide: &Buffer,
    ) {
        let (full, size) = (frame.size(), self.lowest.size());
        let params = TrackParams {
            full_width: full.width,
            full_height: full.height,
            width: size.width,
            height: size.height,
            frame_index: f32::from(index),
            _padding: [0; 3],
        };
        let buffers = [
            frame.buffer(),
            gain.buffer(),
            guide,
            self.lowest.buffer(),
            self.highest.buffer(),
            self.lowest_share.buffer(),
            self.highest_share.buffer(),
        ];
        self.track.encode(gpu, encoder, size, &params, &buffers);
    }

    /// Records clamping `image`, of the frames' size, to the range.
    pub(crate) fn encode_clamp(
        &self,
        gpu: &GpuContext,
        encoder: &mut CommandEncoder,
        image: &GpuImage,
    ) {
        let full = image.size();
        let params = ClampParams {
            full_width: full.width,
            full_height: full.height,
            width: self.lowest.size().width,
            _padding: 0,
        };
        let buffers = [
            self.lowest.buffer(),
            self.highest.buffer(),
            self.lowest_share.buffer(),
            self.highest_share.buffer(),
            image.buffer(),
        ];
        self.clamp.encode(gpu, encoder, full, &params, &buffers);
    }
}
