//! The fixed-size header at the start of a cached result file.

use std::io;
use std::io::{Read, Write};
use std::mem;

use bytemuck::{Pod, Zeroable};

use super::cache_error::CacheError;
use crate::align::Alignment;
use crate::raster::ImageSize;
use crate::stack::{BlendMethod, FocusSettings, StackSettings};

/// Marks a file as a cached Focus Stacker result.
const MAGIC: [u8; 8] = *b"FSRESULT";

/// Version of the file layout. Bump it when the layout changes, so older files are
/// rejected instead of misread.
const FORMAT_VERSION: u32 = 1;

/// Bytes stored per pixel: red, green and blue as `f16`, then the depth index as `u16`.
const BYTES_PER_PIXEL: u64 = 8;

/// The header as stored. The cache never leaves this Mac, so values are in its native
/// byte order.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawHeader {
    magic: [u8; 8],
    version: u32,
    width: u32,
    height: u32,
    frame_count: u32,
    alignment: u32,
    blend: u32,
    blur_sigma: f32,
    sharpness_power: f32,
}

/// What a cached result says about itself, readable without loading its pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResultHeader {
    /// Width and height of the image and the depth map.
    pub size: ImageSize,
    /// Number of frames that were stacked.
    pub frame_count: usize,
    /// The settings the stack was stacked with.
    pub settings: StackSettings,
}

impl ResultHeader {
    /// Length of the header in the file, in bytes.
    pub(super) const LEN: u64 = mem::size_of::<RawHeader>() as u64;

    /// Length of the pixel data that follows the header, in bytes.
    pub(super) fn data_len(&self) -> u64 {
        u64::from(self.size.width) * u64::from(self.size.height) * BYTES_PER_PIXEL
    }

    pub(super) fn write_to(&self, writer: &mut impl Write) -> io::Result<()> {
        let raw = RawHeader {
            magic: MAGIC,
            version: FORMAT_VERSION,
            width: self.size.width,
            height: self.size.height,
            // The depth map holds `u16` indices, so the count always fits.
            frame_count: u32::try_from(self.frame_count).unwrap_or(u32::MAX),
            alignment: alignment_code(self.settings.alignment),
            blend: blend_code(self.settings.blend),
            blur_sigma: self.settings.focus.blur_sigma,
            sharpness_power: self.settings.focus.sharpness_power,
        };
        writer.write_all(bytemuck::bytes_of(&raw))
    }

    pub(super) fn read_from(reader: &mut impl Read) -> Result<Self, CacheError> {
        let mut raw = RawHeader::zeroed();
        reader
            .read_exact(bytemuck::bytes_of_mut(&mut raw))
            .map_err(CacheError::Read)?;
        if raw.magic != MAGIC || raw.version != FORMAT_VERSION {
            return Err(CacheError::UnknownFormat);
        }
        let (Some(alignment), Some(blend), Ok(frame_count)) = (
            alignment_from_code(raw.alignment),
            blend_from_code(raw.blend),
            usize::try_from(raw.frame_count),
        ) else {
            return Err(CacheError::UnknownFormat);
        };
        let focus = FocusSettings {
            blur_sigma: raw.blur_sigma,
            sharpness_power: raw.sharpness_power,
        };
        Ok(Self {
            size: ImageSize::new(raw.width, raw.height),
            frame_count,
            settings: StackSettings {
                alignment,
                focus,
                blend,
            },
        })
    }
}

fn alignment_code(alignment: Alignment) -> u32 {
    match alignment {
        Alignment::Off => 0,
        Alignment::Auto => 1,
    }
}

fn alignment_from_code(code: u32) -> Option<Alignment> {
    match code {
        0 => Some(Alignment::Off),
        1 => Some(Alignment::Auto),
        _ => None,
    }
}

fn blend_code(blend: BlendMethod) -> u32 {
    match blend {
        BlendMethod::Pyramid => 0,
        BlendMethod::WeightedAverage => 1,
    }
}

fn blend_from_code(code: u32) -> Option<BlendMethod> {
    match code {
        0 => Some(BlendMethod::Pyramid),
        1 => Some(BlendMethod::WeightedAverage),
        _ => None,
    }
}
