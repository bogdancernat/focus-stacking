//! Finds the Exif IFD and the Olympus maker note's `CameraSettings` and `Equipment`
//! IFDs in an ORF, and reads how the camera was held.

use std::io::{Read, Seek};

use crate::raster::Orientation;
use crate::tiff_tags::{ByteOrder, Ifd, IfdLayout, IfdLocation, TiffError, TiffReader, ValueData};

/// Exif IFD pointer in IFD 0 (Exif 2.32 spec, section 4.6.3).
const EXIF_IFD_TAG: u16 = 0x8769;

/// `Orientation` in IFD 0 (Exif 2.32 spec, section 4.6.4).
const ORIENTATION_TAG: u16 = 0x0112;

/// `MakerNote` in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const MAKER_NOTE_TAG: u16 = 0x927C;

/// Signature at the start of a new-style Olympus maker note, which the E-M1 III
/// writes (ExifTool's Olympus notes). A byte order mark and a 2-byte version follow.
const SIGNATURE: [u8; 8] = *b"OLYMPUS\0";

/// Length of the maker-note header: signature, byte order mark and version.
/// The maker-note IFD starts right after it.
const HEADER_LEN: u64 = 12;

/// `CameraSettings` sub-IFD of the maker note (ExifTool's Olympus tags).
const CAMERA_SETTINGS_TAG: u16 = 0x2020;

/// `Equipment` sub-IFD of the maker note, describing camera body and lens
/// (ExifTool's Olympus tags).
const EQUIPMENT_TAG: u16 = 0x2010;

/// Error returned when an ORF's Exif IFD or maker note cannot be found or read.
#[derive(Debug, thiserror::Error)]
pub enum OrfMetadataError {
    /// The TIFF structure is corrupt.
    #[error("cannot read metadata")]
    Tiff(#[from] TiffError),

    /// A tag that every supported camera writes is missing.
    #[error("missing {0} tag")]
    MissingTag(&'static str),

    /// The maker note is not one this app can read; only Olympus cameras are supported.
    #[error("unsupported maker note, expected an olympus camera")]
    UnsupportedMakerNote,
}

/// Reads the Exif IFD that `ifd0`, the file's first IFD, points to.
///
/// # Errors
///
/// Returns an error if there is no Exif IFD, or it is corrupt.
pub(crate) fn read_exif_ifd<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    ifd0: &Ifd,
) -> Result<Ifd, OrfMetadataError> {
    let exif_entry = ifd0
        .entry(EXIF_IFD_TAG)
        .ok_or(OrfMetadataError::MissingTag("Exif IFD"))?;
    Ok(tiff.read_sub_ifd(exif_entry)?)
}

/// Reads the main IFD of the Olympus maker note that `exif` points to.
///
/// Offsets inside the returned IFD count from the maker-note start.
///
/// # Errors
///
/// Returns [`OrfMetadataError::UnsupportedMakerNote`] if it is not a new-style
/// Olympus maker note, [`OrfMetadataError::MissingTag`] if there is none, or
/// [`OrfMetadataError::Tiff`] if it is corrupt.
pub(crate) fn read_maker_note<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    exif: &Ifd,
) -> Result<Ifd, OrfMetadataError> {
    let maker_note = exif
        .entry(MAKER_NOTE_TAG)
        .ok_or(OrfMetadataError::MissingTag("MakerNote"))?;
    // A maker note of 4 bytes or fewer is stored inline and cannot hold an IFD.
    let ValueData::At(start) = maker_note.data else {
        return Err(OrfMetadataError::UnsupportedMakerNote);
    };
    let header = tiff.read_bytes_at(start, HEADER_LEN)?;
    let byte_order = parse_header(&header).ok_or(OrfMetadataError::UnsupportedMakerNote)?;

    // Offsets inside the maker note count from its start, not from the file start.
    let layout = IfdLayout {
        byte_order,
        offset_base: start,
    };
    Ok(tiff.read_ifd(IfdLocation {
        position: start.saturating_add(HEADER_LEN),
        layout,
    })?)
}

/// Reads the `CameraSettings` IFD of `maker_note`, from [`read_maker_note`].
///
/// # Errors
///
/// Returns [`OrfMetadataError::MissingTag`] if there is none, or
/// [`OrfMetadataError::Tiff`] if it is corrupt.
pub(crate) fn read_camera_settings<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    maker_note: &Ifd,
) -> Result<Ifd, OrfMetadataError> {
    let settings_entry = maker_note
        .entry(CAMERA_SETTINGS_TAG)
        .ok_or(OrfMetadataError::MissingTag("CameraSettings"))?;
    Ok(tiff.read_sub_ifd(settings_entry)?)
}

/// Reads the `Equipment` IFD of `maker_note`, from [`read_maker_note`], if it has one.
///
/// # Errors
///
/// Returns an error if the IFD is corrupt.
pub(crate) fn read_equipment<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    maker_note: &Ifd,
) -> Result<Option<Ifd>, TiffError> {
    let Some(equipment_entry) = maker_note.entry(EQUIPMENT_TAG) else {
        return Ok(None);
    };
    tiff.read_sub_ifd(equipment_entry).map(Some)
}

/// Reads how the camera was held from `ifd0`'s `Orientation` tag. A missing, damaged
/// or unknown value reads as upright: the frame then shows as stored, as before.
pub(crate) fn read_orientation<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    ifd0: &Ifd,
) -> Orientation {
    let Some(entry) = ifd0.entry(ORIENTATION_TAG) else {
        return Orientation::Upright;
    };
    let value = match tiff.read_u16s(entry) {
        Ok(values) => values.first().copied(),
        Err(error) => {
            tracing::debug!("Cannot read the orientation: {error}");
            None
        }
    };
    value.and_then(Orientation::from_exif).unwrap_or_else(|| {
        tracing::debug!("Unknown orientation {value:?}, showing the frame as stored");
        Orientation::Upright
    })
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
