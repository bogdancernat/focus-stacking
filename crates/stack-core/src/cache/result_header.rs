//! The header at the start of a cached result file: fixed-size fields, then the
//! indices of the frames that were stacked.

use std::io;
use std::io::{Read, Write};
use std::mem;

use bytemuck::{Pod, Zeroable};

use super::cache_error::CacheError;
use crate::align::Alignment;
use crate::raster::ImageSize;
use crate::stack::{FocusSettings, Smoothing, StackSettings};

/// Marks a file as a cached Focus Stacker result.
const MAGIC: [u8; 8] = *b"FSRESULT";

/// Version of the file layout. Bump it when the layout changes, or when results are
/// stacked differently enough to be redone, so older files are rejected instead of
/// misread. Version 3 dropped the weighted average and changed how pyramid fusion
/// measures detail and evens out brightness.
const FORMAT_VERSION: u32 = 3;

/// Most frames a result can be stacked from: the depth map stores frame indices as `u16`.
/// Also bounds what a damaged header can make us allocate.
const MAX_STACKED_FRAMES: usize = 1 << 16;

/// Bytes stored per stacked frame's index, a `u32`.
const BYTES_PER_FRAME_INDEX: u64 = 4;

/// Bytes stored per pixel: red, green and blue as `f16`, then the depth index as `u16`.
const BYTES_PER_PIXEL: u64 = 8;

/// The fixed-size fields as stored. The cache never leaves this Mac, so values are in
/// its native byte order.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawHeader {
    magic: [u8; 8],
    version: u32,
    width: u32,
    height: u32,
    frame_count: u32,
    alignment: u32,
    smoothing: u32,
    blur_sigma: f32,
    sharpness_power: f32,
}

/// Length of the fixed-size fields in the file, in bytes.
const RAW_LEN: u64 = mem::size_of::<RawHeader>() as u64;

/// What a cached result says about itself, readable without loading its pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct ResultHeader {
    /// Width and height of the image and the depth map.
    pub size: ImageSize,
    /// The frames that were stacked, by index into the stack's frames, in shot order.
    /// The depth map's frame indices count through this list.
    pub stacked_frames: Vec<usize>,
    /// The settings the stack was stacked with.
    pub settings: StackSettings,
}

impl ResultHeader {
    /// Length of the pixel data that follows the header, in bytes.
    pub(super) fn data_len(&self) -> u64 {
        u64::from(self.size.width) * u64::from(self.size.height) * BYTES_PER_PIXEL
    }

    pub(super) fn write_to(&self, writer: &mut impl Write) -> io::Result<()> {
        let indices = self
            .stacked_frames
            .iter()
            .map(|&index| u32::try_from(index))
            .collect::<Result<Vec<u32>, _>>()
            .map_err(|_| invalid_input("a stacked frame's index doesn't fit in 32 bits"))?;
        let frame_count =
            u32::try_from(indices.len()).map_err(|_| invalid_input("too many stacked frames"))?;
        let raw = RawHeader {
            magic: MAGIC,
            version: FORMAT_VERSION,
            width: self.size.width,
            height: self.size.height,
            frame_count,
            alignment: alignment_code(self.settings.alignment),
            smoothing: smoothing_code(self.settings.smoothing),
            blur_sigma: self.settings.focus.blur_sigma,
            sharpness_power: self.settings.focus.sharpness_power,
        };
        writer.write_all(bytemuck::bytes_of(&raw))?;
        writer.write_all(bytemuck::cast_slice(&indices))
    }

    /// Reads a header. Returns it with its length in the file, in bytes.
    pub(super) fn read_from(reader: &mut impl Read) -> Result<(Self, u64), CacheError> {
        let mut raw = RawHeader::zeroed();
        reader
            .read_exact(bytemuck::bytes_of_mut(&mut raw))
            .map_err(CacheError::Read)?;
        let (Some(alignment), Some(smoothing), Ok(frame_count)) = (
            alignment_from_code(raw.alignment),
            smoothing_from_code(raw.smoothing),
            usize::try_from(raw.frame_count),
        ) else {
            return Err(CacheError::UnknownFormat);
        };
        if raw.magic != MAGIC || raw.version != FORMAT_VERSION || frame_count > MAX_STACKED_FRAMES {
            return Err(CacheError::UnknownFormat);
        }
        let stacked_frames = read_frame_list(reader, frame_count)?;
        let len = RAW_LEN + u64::from(raw.frame_count) * BYTES_PER_FRAME_INDEX;
        let focus = FocusSettings {
            blur_sigma: raw.blur_sigma,
            sharpness_power: raw.sharpness_power,
        };
        let settings = StackSettings {
            alignment,
            focus,
            smoothing,
        };
        let header = Self {
            size: ImageSize::new(raw.width, raw.height),
            stacked_frames,
            settings,
        };
        Ok((header, len))
    }
}

/// Reads `frame_count` frame indices, which must rise strictly, as written.
fn read_frame_list(reader: &mut impl Read, frame_count: usize) -> Result<Vec<usize>, CacheError> {
    let mut indices = vec![0_u32; frame_count];
    reader
        .read_exact(bytemuck::cast_slice_mut(&mut indices))
        .map_err(CacheError::Read)?;
    let stacked_frames = indices
        .into_iter()
        .map(usize::try_from)
        .collect::<Result<Vec<usize>, _>>()
        .map_err(|_| CacheError::UnknownFormat)?;
    if !stacked_frames.is_sorted_by(|a, b| a < b) {
        return Err(CacheError::UnknownFormat);
    }
    Ok(stacked_frames)
}

fn invalid_input(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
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

fn smoothing_code(smoothing: Smoothing) -> u32 {
    match smoothing {
        Smoothing::Low => 0,
        Smoothing::Medium => 1,
        Smoothing::High => 2,
    }
}

fn smoothing_from_code(code: u32) -> Option<Smoothing> {
    match code {
        0 => Some(Smoothing::Low),
        1 => Some(Smoothing::Medium),
        2 => Some(Smoothing::High),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
