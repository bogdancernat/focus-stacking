//! The 8-byte header at the start of a TIFF or ORF file.

use super::byte_order::ByteOrder;
use super::ifd_location::{IfdLayout, IfdLocation};
use super::tiff_error::TiffError;

/// Size of the header: byte order mark, magic number and IFD 0 offset (TIFF 6.0 spec, section 2).
pub(crate) const HEADER_LEN: usize = 8;

/// Magic number of a standard TIFF file (TIFF 6.0 spec, section 2).
const TIFF_MAGIC: u16 = 42;

/// Magic numbers that Olympus writes in ORF files instead of 42: `"RO"` and
/// `"RS"`, read as little-endian numbers (ExifTool's ORF notes). The E-M1 III writes `"RO"`.
const OLYMPUS_MAGICS: [u16; 2] = [0x4F52, 0x5352];

/// Parses a TIFF or ORF header and returns where IFD 0 starts.
///
/// # Errors
///
/// Returns [`TiffError::UnknownByteOrder`] or [`TiffError::UnknownMagic`] if
/// the bytes are not a TIFF or ORF header.
pub(crate) fn parse_header(header: [u8; HEADER_LEN]) -> Result<IfdLocation, TiffError> {
    let [o0, o1, m0, m1, f0, f1, f2, f3] = header;
    let byte_order = ByteOrder::from_mark([o0, o1]).ok_or(TiffError::UnknownByteOrder([o0, o1]))?;

    let magic = byte_order.decode_u16([m0, m1]);
    if magic != TIFF_MAGIC && !OLYMPUS_MAGICS.contains(&magic) {
        return Err(TiffError::UnknownMagic(magic));
    }

    let layout = IfdLayout {
        byte_order,
        offset_base: 0,
    };
    let first_ifd_offset = byte_order.decode_u32([f0, f1, f2, f3]);
    Ok(IfdLocation {
        position: layout.position_of(first_ifd_offset),
        layout,
    })
}
