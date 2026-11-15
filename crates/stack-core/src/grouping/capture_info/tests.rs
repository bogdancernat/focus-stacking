//! Tests for reading capture info, on tiny ORF files built in memory.

use std::io::Cursor;

use super::*;

const ASCII: u16 = 2;
const SHORT: u16 = 3;
const RATIONAL: u16 = 5;
const UNDEFINED: u16 = 7;
const IFD: u16 = 13;

/// Length of the fixed part of an IFD: entry count, one 12-byte entry per tag, and
/// the next-IFD offset.
fn table_len(entry_count: usize) -> u32 {
    u32::try_from(2 + 12 * entry_count + 4).expect("a test IFD is small")
}

/// One IFD entry, with its value as stored.
struct Entry {
    tag: u16,
    field_type: u16,
    count: u32,
    value: Vec<u8>,
}

impl Entry {
    fn ascii(tag: u16, text: &str) -> Self {
        let mut value = text.as_bytes().to_vec();
        value.push(0);
        let count = u32::try_from(value.len()).expect("short text");
        Self::new(tag, ASCII, count, value)
    }

    fn sub_ifd(tag: u16, offset: u32) -> Self {
        Self::new(tag, IFD, 1, offset.to_le_bytes().to_vec())
    }

    fn new(tag: u16, field_type: u16, count: u32, value: Vec<u8>) -> Self {
        Self {
            tag,
            field_type,
            count,
            value,
        }
    }

    /// Bytes stored after the table: values over 4 bytes, padded to an even length.
    fn out_of_line_len(&self) -> u32 {
        let len = u32::try_from(self.value.len()).expect("small value");
        if len <= 4 { 0 } else { len + len % 2 }
    }
}

/// Encodes `entries` as a little-endian IFD at `position`, its larger values right
/// after the table. `position` counts from wherever the IFD's offsets count from.
fn ifd(position: u32, entries: &[Entry]) -> Vec<u8> {
    let mut table = u16::try_from(entries.len())
        .expect("few entries")
        .to_le_bytes()
        .to_vec();
    let mut values = Vec::new();
    let values_start = position + table_len(entries.len());
    for entry in entries {
        table.extend(entry.tag.to_le_bytes());
        table.extend(entry.field_type.to_le_bytes());
        table.extend(entry.count.to_le_bytes());
        if entry.out_of_line_len() == 0 {
            let mut inline = entry.value.clone();
            inline.resize(4, 0);
            table.extend(inline);
        } else {
            let offset = values_start + u32::try_from(values.len()).expect("small IFD");
            table.extend(offset.to_le_bytes());
            values.extend(&entry.value);
            values.resize(values.len().next_multiple_of(2), 0);
        }
    }
    table.extend(0_u32.to_le_bytes());
    table.extend(values);
    table
}

fn ifd_len(entries: &[Entry]) -> u32 {
    table_len(entries.len()) + entries.iter().map(Entry::out_of_line_len).sum::<u32>()
}

/// An Olympus maker note in focus-bracketing mode, its `Equipment` IFD naming `lens`.
/// Its offsets count from its own start, so it can sit anywhere in the file.
fn maker_note(lens: Option<&str>) -> Vec<u8> {
    let header = b"OLYMPUS\0II\x03\0";
    let header_len = u32::try_from(header.len()).expect("12 bytes");
    let drive_mode: Vec<u8> = [5_u16, 3, 64, 0, 4, 35]
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    let settings = [Entry::new(DRIVE_MODE_TAG, SHORT, 6, drive_mode)];
    let equipment: Vec<Entry> = lens
        .map(|lens| Entry::ascii(EQUIPMENT_LENS_MODEL_TAG, lens))
        .into_iter()
        .collect();
    let settings_at = header_len + table_len(2);
    let equipment_at = settings_at + ifd_len(&settings);
    let main = [
        Entry::sub_ifd(0x2010, equipment_at),
        Entry::sub_ifd(0x2020, settings_at),
    ];

    let mut bytes = header.to_vec();
    bytes.extend(ifd(header_len, &main));
    bytes.extend(ifd(settings_at, &settings));
    bytes.extend(ifd(equipment_at, &equipment));
    bytes
}

/// An E-M1 III style ORF with `exif_lens` in the Exif IFD and `maker_note_lens` in
/// the maker note.
fn orf(exif_lens: Option<&str>, maker_note_lens: Option<&str>) -> Vec<u8> {
    let ifd0_with = |exif_at| {
        [
            Entry::ascii(MAKE_TAG, "OM Digital Solutions  "),
            Entry::ascii(MODEL_TAG, "E-M1MarkIII"),
            Entry::sub_ifd(0x8769, exif_at),
        ]
    };
    let exif_at = 8 + ifd_len(&ifd0_with(0));
    let focal_length: Vec<u8> = [60_u32, 1]
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    let note = maker_note(maker_note_lens);
    let note_len = u32::try_from(note.len()).expect("small maker note");
    let mut exif = vec![
        Entry::ascii(DATE_TIME_ORIGINAL_TAG, "2026:11:15 10:20:30"),
        Entry::new(FOCAL_LENGTH_TAG, RATIONAL, 1, focal_length),
        Entry::new(0x927C, UNDEFINED, note_len, note),
    ];
    if let Some(lens) = exif_lens {
        exif.push(Entry::ascii(LENS_MODEL_TAG, lens));
    }

    let mut bytes = b"II".to_vec();
    bytes.extend(0x4F52_u16.to_le_bytes()); // "IIRO", as the E-M1 III writes
    bytes.extend(8_u32.to_le_bytes());
    bytes.extend(ifd(8, &ifd0_with(exif_at)));
    bytes.extend(ifd(exif_at, &exif));
    bytes
}

fn read(bytes: Vec<u8>) -> CaptureInfo {
    read_from(Cursor::new(bytes)).expect("a valid synthetic ORF")
}

#[test]
fn reads_camera_lens_and_focal_length() {
    let info = read(orf(
        Some("OLYMPUS M.60mm F2.8 Macro"),
        Some("Maker note lens"),
    ));

    assert_eq!(info.make.as_deref(), Some("OM Digital Solutions"));
    assert_eq!(info.model.as_deref(), Some("E-M1MarkIII"));
    assert_eq!(info.lens.as_deref(), Some("OLYMPUS M.60mm F2.8 Macro"));
    assert_eq!(info.focal_length_mm, Some(60.0));
    assert!(matches!(info.drive_mode, DriveMode::FocusBracket { .. }));
}

#[test]
fn falls_back_to_the_maker_note_lens() {
    let info = read(orf(None, Some("OLYMPUS M.12-40mm F2.8")));
    assert_eq!(info.lens.as_deref(), Some("OLYMPUS M.12-40mm F2.8"));
}

#[test]
fn a_missing_lens_is_none() {
    let info = read(orf(None, None));
    assert_eq!(info.lens, None);
    assert_eq!(info.model.as_deref(), Some("E-M1MarkIII"));
}
