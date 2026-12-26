//! The file layout of a result's retouches: a header, then each retouched tile.

use bytemuck::{Pod, Zeroable};
use half::f16;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use crate::raster::{ImageSize, LinearImage};
use crate::retouch::{RetouchedTiles, TileIndex};

/// Marks a file as Focaccia's retouches.
const MAGIC: [u8; 8] = *b"FSRETOUC";

/// Version of the layout. Bump it when the layout or the size of a tile changes.
const FORMAT_VERSION: u32 = 1;

/// Color channels stored per pixel: red, green and blue. Alpha is always opaque.
const STORED_CHANNELS: usize = 3;

/// Bytes stored per pixel: one `f16` per channel, as in a cached result.
const PIXEL_BYTES: usize = STORED_CHANNELS * size_of::<u16>();

/// The header as stored. The cache never leaves this Mac, so values are in its native
/// byte order.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawHeader {
    magic: [u8; 8],
    version: u32,
    width: u32,
    height: u32,
    tile_count: u32,
}

/// What precedes a tile's pixels.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawTile {
    column: u32,
    row: u32,
}

/// `retouches` as the bytes of a file.
pub(super) fn encode(retouches: &RetouchedTiles) -> Vec<u8> {
    let header = RawHeader {
        magic: MAGIC,
        version: FORMAT_VERSION,
        width: retouches.size.width,
        height: retouches.size.height,
        tile_count: u32::try_from(retouches.tiles.len()).unwrap_or(u32::MAX),
    };
    let tiles: Vec<Vec<u8>> = retouches
        .tiles
        .par_iter()
        .map(|(tile, pixels)| encode_tile(*tile, pixels))
        .collect();
    let mut bytes = bytemuck::bytes_of(&header).to_vec();
    bytes.extend(tiles.into_iter().flatten());
    bytes
}

fn encode_tile(tile: TileIndex, pixels: &[f32]) -> Vec<u8> {
    let raw = RawTile {
        column: tile.column,
        row: tile.row,
    };
    let mut bytes = Vec::with_capacity(size_of::<RawTile>() + pixels.len() * PIXEL_BYTES);
    bytes.extend_from_slice(bytemuck::bytes_of(&raw));
    let (pixels, _) = pixels.as_chunks::<{ LinearImage::CHANNELS }>();
    for &[red, green, blue, _] in pixels {
        for value in [red, green, blue] {
            bytes.extend_from_slice(&f16::from_f32(value).to_ne_bytes());
        }
    }
    bytes
}

/// Reads retouches back, or returns `None` if `bytes` aren't in the layout [`encode`]
/// writes.
pub(super) fn decode(bytes: &[u8]) -> Option<RetouchedTiles> {
    let (header, mut rest) = bytes.split_at_checked(size_of::<RawHeader>())?;
    let header: RawHeader = bytemuck::pod_read_unaligned(header);
    if header.magic != MAGIC || header.version != FORMAT_VERSION {
        return None;
    }
    let mut retouches = RetouchedTiles::none(ImageSize::new(header.width, header.height));
    for _ in 0..header.tile_count {
        let (raw, after) = rest.split_at_checked(size_of::<RawTile>())?;
        let raw: RawTile = bytemuck::pod_read_unaligned(raw);
        let tile = TileIndex {
            column: raw.column,
            row: raw.row,
        };
        let pixel_count = tile.area(retouches.size)?.size.pixel_count();
        let (stored, after) = after.split_at_checked(pixel_count * PIXEL_BYTES)?;
        retouches.tiles.insert(tile, decode_pixels(stored).into());
        rest = after;
    }
    rest.is_empty().then_some(retouches)
}

fn decode_pixels(stored: &[u8]) -> Vec<f32> {
    let (pixels, _) = stored.as_chunks::<PIXEL_BYTES>();
    pixels
        .iter()
        .flat_map(|&[r0, r1, g0, g1, b0, b1]| {
            let value = |bytes| f16::from_ne_bytes(bytes).to_f32();
            [value([r0, r1]), value([g0, g1]), value([b0, b1]), 1.0]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two retouched tiles, one of them cut off by the image's corner.
    fn retouches() -> RetouchedTiles {
        let size = ImageSize::new(130, 129);
        let mut retouches = RetouchedTiles::none(size);
        // Values that `f16` holds exactly, so they must come back unchanged.
        for (column, row, value) in [(0, 0, 0.5), (1, 1, 0.25)] {
            let tile = TileIndex { column, row };
            let area = tile.area(size).expect("the tile lies in the image");
            let pixels = [value, 0.125, 2.0, 1.0].repeat(area.size.pixel_count());
            retouches.tiles.insert(tile, pixels.into());
        }
        retouches
    }

    #[test]
    fn retouches_read_back_as_written() {
        assert_eq!(decode(&encode(&retouches())), Some(retouches()));
    }

    #[test]
    fn damaged_files_are_rejected() {
        let bytes = encode(&retouches());
        assert_eq!(decode(&bytes[..bytes.len() - 1]), None);
        assert_eq!(decode(&bytes[..10]), None);
        let mut longer = bytes.clone();
        longer.push(0);
        assert_eq!(decode(&longer), None);
        let mut other_version = bytes;
        other_version[8] += 1;
        assert_eq!(decode(&other_version), None);
    }
}
