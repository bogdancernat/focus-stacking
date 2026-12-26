//! The file layout of a result's frame placements: a header, then one record per frame.

use bytemuck::{Pod, Zeroable};
use nalgebra::Matrix3;

use crate::align::Homography;
use crate::raster::{ImageSize, PixelRect};
use crate::stack::{FramePlacement, FramePlacements};

/// Marks a file as Focaccia's frame placements.
const MAGIC: [u8; 8] = *b"FSPLACES";

/// Version of the layout. Bump it when the layout changes.
const FORMAT_VERSION: u32 = 1;

/// The header as stored. The cache never leaves this Mac, so values are in its native
/// byte order.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawHeader {
    magic: [u8; 8],
    version: u32,
    crop_x: u32,
    crop_y: u32,
    crop_width: u32,
    crop_height: u32,
    _padding: u32,
}

/// One frame's placement as stored.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct RawPlacement {
    /// The homography's matrix, column by column.
    reference_to_frame: [f64; 9],
    brightness: f64,
}

/// `placements` as the bytes of a file.
pub(super) fn encode(placements: &FramePlacements) -> Vec<u8> {
    let crop = placements.crop;
    let header = RawHeader {
        magic: MAGIC,
        version: FORMAT_VERSION,
        crop_x: crop.x,
        crop_y: crop.y,
        crop_width: crop.size.width,
        crop_height: crop.size.height,
        _padding: 0,
    };
    let mut bytes = bytemuck::bytes_of(&header).to_vec();
    for frame in &placements.frames {
        let mut reference_to_frame = [0.0; 9];
        reference_to_frame.copy_from_slice(frame.reference_to_frame.matrix().as_slice());
        let raw = RawPlacement {
            reference_to_frame,
            brightness: f64::from(frame.brightness),
        };
        bytes.extend_from_slice(bytemuck::bytes_of(&raw));
    }
    bytes
}

/// Reads placements back, or returns `None` if `bytes` aren't in the layout [`encode`]
/// writes.
pub(super) fn decode(bytes: &[u8]) -> Option<FramePlacements> {
    let (header, records) = bytes.split_at_checked(size_of::<RawHeader>())?;
    let header: RawHeader = bytemuck::pod_read_unaligned(header);
    let (records, []) = records.as_chunks::<{ size_of::<RawPlacement>() }>() else {
        return None;
    };
    if header.magic != MAGIC || header.version != FORMAT_VERSION {
        return None;
    }
    let frames = records
        .iter()
        .map(|record| {
            let raw: RawPlacement = bytemuck::pod_read_unaligned(record);
            let matrix = Matrix3::from_column_slice(&raw.reference_to_frame);
            FramePlacement {
                reference_to_frame: Homography::from_matrix(matrix),
                brightness: raw.brightness as f32,
            }
        })
        .collect();
    let size = ImageSize::new(header.crop_width, header.crop_height);
    Some(FramePlacements {
        crop: PixelRect::new(header.crop_x, header.crop_y, size),
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placements() -> FramePlacements {
        // Every entry differs, so a transposed matrix would show.
        let matrix = Matrix3::new(1.01, 0.02, 3.5, -0.02, 0.99, -4.25, 1e-6, 2e-6, 1.0);
        FramePlacements {
            crop: PixelRect::new(39, 68, ImageSize::new(5085, 3776)),
            frames: vec![
                FramePlacement {
                    reference_to_frame: Homography::identity(),
                    brightness: 1.0,
                },
                FramePlacement {
                    reference_to_frame: Homography::from_matrix(matrix),
                    brightness: 0.961,
                },
            ],
        }
    }

    #[test]
    fn placements_read_back_as_written() {
        assert_eq!(decode(&encode(&placements())), Some(placements()));
    }

    #[test]
    fn damaged_files_are_rejected() {
        let bytes = encode(&placements());
        assert_eq!(decode(&bytes[..bytes.len() - 1]), None);
        assert_eq!(decode(&bytes[..10]), None);
        let mut other_version = bytes;
        other_version[8] += 1;
        assert_eq!(decode(&other_version), None);
    }
}
