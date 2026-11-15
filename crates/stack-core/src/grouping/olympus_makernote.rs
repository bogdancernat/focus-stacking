//! Reads the drive mode from an Olympus maker note.

use std::io::{Read, Seek};

use super::capture_info_error::CaptureInfoError;
use super::drive_mode::DriveMode;
use crate::tiff_tags::{ByteOrder, IfdEntry, IfdLayout, IfdLocation, TiffReader, ValueData};

/// Signature at the start of a new-style Olympus maker note, which the E-M1 III
/// writes (ExifTool's Olympus notes). A byte order mark and a 2-byte version follow.
const SIGNATURE: [u8; 8] = *b"OLYMPUS\0";

/// Length of the maker-note header: signature, byte order mark and version.
/// The maker-note IFD starts right after it.
const HEADER_LEN: u64 = 12;

/// `CameraSettings` sub-IFD of the maker note (ExifTool's Olympus tags).
const CAMERA_SETTINGS_TAG: u16 = 0x2020;

/// `DriveMode` in the `CameraSettings` IFD (ExifTool's Olympus tags; see `PLAN.md` §5).
const DRIVE_MODE_TAG: u16 = 0x0600;

/// Reads the drive mode from the maker note that `maker_note` points to.
///
/// # Errors
///
/// Returns [`CaptureInfoError::UnsupportedMakerNote`] if it is not a new-style
/// Olympus maker note, [`CaptureInfoError::MissingTag`] if it has no drive
/// mode, or [`CaptureInfoError::Tiff`] if it is corrupt.
pub(crate) fn read_drive_mode<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    maker_note: &IfdEntry,
) -> Result<DriveMode, CaptureInfoError> {
    // A maker note of 4 bytes or fewer is stored inline and cannot hold an IFD.
    let ValueData::At(start) = maker_note.data else {
        return Err(CaptureInfoError::UnsupportedMakerNote);
    };
    let header = tiff.read_bytes_at(start, HEADER_LEN)?;
    let byte_order = parse_header(&header).ok_or(CaptureInfoError::UnsupportedMakerNote)?;

    // Offsets inside the maker note count from its start, not from the file start.
    let layout = IfdLayout {
        byte_order,
        offset_base: start,
    };
    let maker_note_ifd = tiff.read_ifd(IfdLocation {
        position: start.saturating_add(HEADER_LEN),
        layout,
    })?;

    let settings_entry = maker_note_ifd
        .entry(CAMERA_SETTINGS_TAG)
        .ok_or(CaptureInfoError::MissingTag("CameraSettings"))?;
    let camera_settings = tiff.read_sub_ifd(settings_entry)?;
    let drive_mode_entry = camera_settings
        .entry(DRIVE_MODE_TAG)
        .ok_or(CaptureInfoError::MissingTag("DriveMode"))?;
    let values = tiff.read_u16s(drive_mode_entry)?;
    Ok(DriveMode::from_values(&values))
}

/// Checks the maker-note signature and returns the byte order the header names.
fn parse_header(header: &[u8]) -> Option<ByteOrder> {
    let after_signature = header.strip_prefix(SIGNATURE.as_slice())?;
    let &mark = after_signature.first_chunk::<2>()?;
    ByteOrder::from_mark(mark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_olympus_header_and_rejects_others() {
        assert_eq!(
            parse_header(b"OLYMPUS\0II\x03\0"),
            Some(ByteOrder::LittleEndian)
        );
        assert_eq!(
            parse_header(b"OLYMPUS\0MM\0\x03"),
            Some(ByteOrder::BigEndian)
        );
        assert_eq!(parse_header(b"OLYMP\0\x01\0\0\0\0\0"), None); // old-style header
        assert_eq!(parse_header(b"OLYMPUS\0XX\x03\0"), None);
        assert_eq!(parse_header(b"OLYMPUS\0"), None);
    }
}
