//! A finished stack as stored in the cache: header, `f16` color, then depth indices.

use std::io;
use std::io::{Read, Write};

use half::f16;
use rayon::iter::{IndexedParallelIterator, ParallelIterator};
use rayon::slice::{ParallelSlice, ParallelSliceMut};

use super::result_header::ResultHeader;
use crate::raster::LinearImage;
use crate::stack::{DepthMap, StackOutput, StackSettings};

/// Color channels stored per pixel: red, green and blue. Alpha is always opaque.
const STORED_CHANNELS: usize = 3;

/// Index of alpha in a [`LinearImage`] pixel.
const ALPHA: usize = 3;

/// Pixels converted at a time, so the `f16` staging buffer stays at a few megabytes
/// instead of a whole frame's worth.
const PIXELS_PER_BAND: usize = 1 << 20;

/// A finished stack, read back from the cache.
#[derive(Debug)]
pub struct CachedResult {
    /// The stacked image, in linear light, accurate to `f16` precision.
    pub image: LinearImage,
    /// The sharpest frame at each pixel.
    pub depth: DepthMap,
    /// The settings it was stacked with.
    pub settings: StackSettings,
}

/// Writes `output`, stacked from the stack's `stacked_frames` with `settings`, in the
/// cache's file layout.
pub(super) fn write_result(
    writer: &mut impl Write,
    output: &StackOutput,
    settings: &StackSettings,
    stacked_frames: &[usize],
) -> io::Result<()> {
    // The depth map's indices count through the stacked frames, so a list of another
    // length would read back as a different stack.
    if stacked_frames.len() != output.depth.frame_count() {
        let message = format!(
            "{} stacked frames listed for a depth map of {}",
            stacked_frames.len(),
            output.depth.frame_count()
        );
        return Err(io::Error::new(io::ErrorKind::InvalidInput, message));
    }
    let header = ResultHeader {
        size: output.image.size(),
        stacked_frames: stacked_frames.to_vec(),
        settings: *settings,
    };
    header.write_to(writer)?;
    write_color(writer, output.image.pixels())?;
    writer.write_all(bytemuck::cast_slice(output.depth.sharpest_frames()))
}

/// Reads the pixel data that follows `header`.
pub(super) fn read_body(reader: &mut impl Read, header: &ResultHeader) -> io::Result<CachedResult> {
    let mut image = LinearImage::zeroed(header.size);
    read_color(reader, &mut image)?;
    let mut sharpest = vec![0_u16; header.size.pixel_count()];
    reader.read_exact(bytemuck::cast_slice_mut(&mut sharpest))?;
    Ok(CachedResult {
        image,
        depth: DepthMap::new(header.size, header.stacked_frames.len(), sharpest),
        settings: header.settings,
    })
}

fn write_color(writer: &mut impl Write, pixels: &[f32]) -> io::Result<()> {
    let mut halves = vec![0_u16; PIXELS_PER_BAND * STORED_CHANNELS];
    for band in pixels.chunks(PIXELS_PER_BAND * LinearImage::CHANNELS) {
        let stored = &mut halves[..band.len() / LinearImage::CHANNELS * STORED_CHANNELS];
        stored
            .par_chunks_exact_mut(STORED_CHANNELS)
            .zip(band.par_chunks_exact(LinearImage::CHANNELS))
            .for_each(|(half, linear)| {
                for (half, &linear) in half.iter_mut().zip(linear) {
                    *half = f16::from_f32(linear).to_bits();
                }
            });
        writer.write_all(bytemuck::cast_slice(stored))?;
    }
    Ok(())
}

fn read_color(reader: &mut impl Read, image: &mut LinearImage) -> io::Result<()> {
    let mut halves = vec![0_u16; PIXELS_PER_BAND * STORED_CHANNELS];
    for band in image
        .pixels_mut()
        .chunks_mut(PIXELS_PER_BAND * LinearImage::CHANNELS)
    {
        let stored = &mut halves[..band.len() / LinearImage::CHANNELS * STORED_CHANNELS];
        reader.read_exact(bytemuck::cast_slice_mut(stored))?;
        band.par_chunks_exact_mut(LinearImage::CHANNELS)
            .zip(stored.par_chunks_exact(STORED_CHANNELS))
            .for_each(|(linear, half)| {
                for (linear, &half) in linear.iter_mut().zip(half) {
                    *linear = f16::from_bits(half).to_f32();
                }
                linear[ALPHA] = 1.0;
            });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;
    use crate::raster::ImageSize;
    use crate::stack::Smoothing;

    #[test]
    fn a_result_reads_back_as_written() {
        let size = ImageSize::new(2, 1);
        // Values that `f16` holds exactly, so they must come back unchanged.
        let pixels = vec![0.5, 0.25, 1.0, 1.0, 0.0, 0.125, 2.0, 1.0];
        let output = StackOutput {
            image: LinearImage::from_pixels(size, pixels.clone()).expect("2 RGBA pixels"),
            depth: DepthMap::new(size, 3, vec![2, 0]),
            placements: None,
        };
        let settings = StackSettings {
            smoothing: Smoothing::Low,
            ..StackSettings::default()
        };

        let mut file = Vec::new();
        write_result(&mut file, &output, &settings, &[0, 4, 7]).expect("writing to memory");
        let mut reader = Cursor::new(file);
        let (header, header_len) = ResultHeader::read_from(&mut reader).expect("a valid header");
        let read = read_body(&mut reader, &header).expect("a complete body");

        assert_eq!(read.image.pixels(), pixels.as_slice());
        assert_eq!(read.depth.sharpest_frames(), [2, 0]);
        assert_eq!(read.depth.frame_count(), 3);
        assert_eq!(read.settings, settings);
        assert_eq!(header.stacked_frames, [0, 4, 7]);
        assert_eq!(reader.position(), header_len + header.data_len());
    }
}
