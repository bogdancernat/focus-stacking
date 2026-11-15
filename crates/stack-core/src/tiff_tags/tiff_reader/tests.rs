//! Tests for [`TiffReader`], on tiny TIFF files built in memory.

use std::io::Cursor;

use super::*;
use crate::tiff_tags::byte_order::ByteOrder;
use crate::tiff_tags::ifd_location::IfdLayout;

const ASCII: u16 = 2;
const SHORT: u16 = 3;
const RATIONAL: u16 = 5;
const UNDEFINED: u16 = 7;
const IFD: u16 = 13;

/// Length of the `OLYMPUS\0II\x03\0` header before the maker-note IFD.
const MAKER_NOTE_HEADER_LEN: u64 = 12;

/// Starts a little-endian file whose IFD 0 follows right after the header.
fn little_endian_header(magic: u16) -> Vec<u8> {
    let mut bytes = b"II".to_vec();
    bytes.extend(magic.to_le_bytes());
    bytes.extend(8u32.to_le_bytes());
    bytes
}

/// Appends a little-endian IFD entry. `value` is the inline value or an offset.
fn push_entry(bytes: &mut Vec<u8>, tag: u16, field_type: u16, count: u32, value: u32) {
    bytes.extend(tag.to_le_bytes());
    bytes.extend(field_type.to_le_bytes());
    bytes.extend(count.to_le_bytes());
    bytes.extend(value.to_le_bytes());
}

fn reader(bytes: Vec<u8>) -> TiffReader<Cursor<Vec<u8>>> {
    TiffReader::new(Cursor::new(bytes)).expect("an in-memory source can always seek")
}

#[test]
fn reads_inline_and_offset_values_from_an_orf() -> Result<(), TiffError> {
    let mut bytes = little_endian_header(0x4F52); // "IIRO", as the E-M1 III writes
    bytes.extend(3u16.to_le_bytes());
    push_entry(&mut bytes, 0x8827, SHORT, 1, 200); // ISO, inline
    push_entry(&mut bytes, 0x9003, ASCII, 11, 46); // capture time, at offset 46
    push_entry(&mut bytes, 0x829A, RATIONAL, 1, 57); // exposure time, at offset 57
    bytes.extend(b"2026:11:15\0");
    bytes.extend(1u32.to_le_bytes());
    bytes.extend(250u32.to_le_bytes());
    let mut tiff = reader(bytes);

    let ifd = tiff.read_first_ifd()?;
    let iso = ifd.entry(0x8827).expect("ISO entry");
    let time = ifd.entry(0x9003).expect("capture time entry");
    let exposure = ifd.entry(0x829A).expect("exposure entry");

    assert_eq!(tiff.read_u16s(iso)?, [200]);
    assert_eq!(tiff.read_u32s(iso)?, [200]);
    assert_eq!(tiff.read_ascii(time)?, "2026:11:15");
    let one_250th = Rational {
        numerator: 1,
        denominator: 250,
    };
    assert_eq!(tiff.read_rationals(exposure)?, [one_250th]);
    assert!(matches!(
        tiff.read_u16s(time),
        Err(TiffError::UnexpectedType { tag: 0x9003, .. })
    ));
    Ok(())
}

#[test]
fn decodes_big_endian_files() -> Result<(), TiffError> {
    let mut bytes = b"MM\x00\x2A\x00\x00\x00\x08".to_vec();
    bytes.extend([0x00, 0x01]); // one entry
    bytes.extend([0x01, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x02]); // tag 0x0100, two SHORTs
    bytes.extend([0x12, 0x34, 0x56, 0x78]); // both values, inline
    let mut tiff = reader(bytes);

    let ifd = tiff.read_first_ifd()?;
    let entry = ifd.entry(0x0100).expect("entry 0x0100");
    assert_eq!(tiff.read_u16s(entry)?, [0x1234, 0x5678]);
    Ok(())
}

#[test]
fn maker_note_offsets_count_from_the_maker_note_start() -> Result<(), TiffError> {
    let mut bytes = little_endian_header(42);
    bytes.extend(1u16.to_le_bytes());
    push_entry(&mut bytes, 0x927C, UNDEFINED, 52, 22); // maker note at file offset 22
    // Inside the maker note, offsets are relative to its start.
    bytes.extend(b"OLYMPUS\0II\x03\0");
    bytes.extend(1u16.to_le_bytes());
    push_entry(&mut bytes, 0x2020, IFD, 1, 26); // camera settings sub-IFD
    bytes.extend(1u16.to_le_bytes());
    push_entry(&mut bytes, 0x0600, SHORT, 6, 40); // drive mode values
    for value in [5u16, 3, 64, 0, 4, 35] {
        bytes.extend(value.to_le_bytes());
    }
    let mut tiff = reader(bytes);

    let ifd0 = tiff.read_first_ifd()?;
    let maker_note = ifd0.entry(0x927C).expect("maker note entry");
    let ValueData::At(maker_note_start) = maker_note.data else {
        panic!(
            "52-byte value should be at an offset, got {:?}",
            maker_note.data
        );
    };
    let layout = IfdLayout {
        byte_order: ByteOrder::LittleEndian,
        offset_base: maker_note_start,
    };
    let maker_note_ifd = tiff.read_ifd(IfdLocation {
        position: maker_note_start + MAKER_NOTE_HEADER_LEN,
        layout,
    })?;
    let settings_entry = maker_note_ifd.entry(0x2020).expect("camera settings");
    let camera_settings = tiff.read_sub_ifd(settings_entry)?;
    let drive_mode = camera_settings.entry(0x0600).expect("drive mode entry");

    assert_eq!(tiff.read_u16s(drive_mode)?, [5, 3, 64, 0, 4, 35]);
    Ok(())
}

#[test]
fn rejects_files_that_are_not_tiff() {
    let unknown_order = reader(b"P1\x2A\0\x08\0\0\0".to_vec()).read_first_ifd();
    assert!(matches!(unknown_order, Err(TiffError::UnknownByteOrder(_))));

    let unknown_magic = reader(little_endian_header(43)).read_first_ifd();
    assert!(matches!(unknown_magic, Err(TiffError::UnknownMagic(43))));

    let too_short = reader(b"II".to_vec()).read_first_ifd();
    assert!(matches!(too_short, Err(TiffError::OutOfBounds { .. })));
}

#[test]
fn corrupt_offsets_and_counts_are_errors() -> Result<(), TiffError> {
    let mut truncated_ifd = little_endian_header(42);
    truncated_ifd.extend(5u16.to_le_bytes()); // claims 5 entries, holds none
    let result = reader(truncated_ifd).read_first_ifd();
    assert!(matches!(result, Err(TiffError::OutOfBounds { .. })));

    let mut bytes = little_endian_header(42);
    bytes.extend(1u16.to_le_bytes());
    push_entry(&mut bytes, 0x9003, ASCII, u32::MAX, u32::MAX);
    let mut tiff = reader(bytes);
    let ifd = tiff.read_first_ifd()?;
    let entry = ifd.entry(0x9003).expect("entry 0x9003");
    assert!(matches!(
        tiff.read_ascii(entry),
        Err(TiffError::OutOfBounds { .. })
    ));
    Ok(())
}
