//! Reads the capture settings and drive mode of a RAW file.

use std::fs::File;
use std::io::{BufReader, Read, Seek};
use std::path::Path;
use std::time::Duration;

use super::capture_info_error::CaptureInfoError;
use super::capture_time::CaptureTime;
use super::drive_mode::DriveMode;
use super::olympus_makernote;
use crate::tiff_tags::{Ifd, Rational, TiffError, TiffReader};

/// Exif IFD pointer in IFD 0 (Exif 2.32 spec, section 4.6.3).
const EXIF_IFD_TAG: u16 = 0x8769;

/// `ExposureTime` in the Exif IFD, in seconds (Exif 2.32 spec, section 4.6.5).
const EXPOSURE_TIME_TAG: u16 = 0x829A;

/// `FNumber` in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const F_NUMBER_TAG: u16 = 0x829D;

/// `PhotographicSensitivity`, formerly `ISOSpeedRatings`, in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const ISO_TAG: u16 = 0x8827;

/// `DateTimeOriginal` in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const DATE_TIME_ORIGINAL_TAG: u16 = 0x9003;

/// `MakerNote` in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const MAKER_NOTE_TAG: u16 = 0x927C;

/// The capture settings of one frame, read from its metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct CaptureInfo {
    /// When the frame was taken.
    pub capture_time: CaptureTime,
    /// The shutter speed, if recorded.
    pub exposure_time: Option<Duration>,
    /// The aperture as an f-number, such as 2.8, if recorded.
    pub f_number: Option<f64>,
    /// The ISO sensitivity, if recorded.
    pub iso: Option<u32>,
    /// Single shot, focus bracketing, or another mode.
    pub drive_mode: DriveMode,
}

/// Reads the capture info of the RAW file at `path`, touching only its metadata.
///
/// # Errors
///
/// Returns an error if the file cannot be opened, is not a supported Olympus
/// RAW file, lacks a capture time or drive mode, or has corrupt metadata.
pub fn read_capture_info(path: &Path) -> Result<CaptureInfo, CaptureInfoError> {
    let file = File::open(path).map_err(CaptureInfoError::Open)?;
    read_from(BufReader::new(file))
}

fn read_from<R: Read + Seek>(source: R) -> Result<CaptureInfo, CaptureInfoError> {
    let mut tiff = TiffReader::new(source)?;
    let ifd0 = tiff.read_first_ifd()?;
    let exif_entry = ifd0
        .entry(EXIF_IFD_TAG)
        .ok_or(CaptureInfoError::MissingTag("Exif IFD"))?;
    let exif = tiff.read_sub_ifd(exif_entry)?;
    let maker_note = exif
        .entry(MAKER_NOTE_TAG)
        .ok_or(CaptureInfoError::MissingTag("MakerNote"))?;

    let exposure = read_first_rational(&mut tiff, &exif, EXPOSURE_TIME_TAG)?;
    let f_number = read_first_rational(&mut tiff, &exif, F_NUMBER_TAG)?;
    Ok(CaptureInfo {
        capture_time: read_capture_time(&mut tiff, &exif)?,
        exposure_time: exposure.and_then(seconds_to_duration),
        f_number: f_number.and_then(Rational::to_f64),
        iso: read_first_u32(&mut tiff, &exif, ISO_TAG)?,
        drive_mode: olympus_makernote::read_drive_mode(&mut tiff, maker_note)?,
    })
}

fn read_capture_time<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    exif: &Ifd,
) -> Result<CaptureTime, CaptureInfoError> {
    let entry = exif
        .entry(DATE_TIME_ORIGINAL_TAG)
        .ok_or(CaptureInfoError::MissingTag("DateTimeOriginal"))?;
    let text = tiff.read_ascii(entry)?;
    CaptureTime::parse_exif(&text).ok_or(CaptureInfoError::InvalidCaptureTime(text))
}

/// Reads the first value of an optional `RATIONAL` tag.
fn read_first_rational<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    ifd: &Ifd,
    tag: u16,
) -> Result<Option<Rational>, TiffError> {
    let Some(entry) = ifd.entry(tag) else {
        return Ok(None);
    };
    Ok(tiff.read_rationals(entry)?.first().copied())
}

/// Reads the first value of an optional `SHORT` or `LONG` tag.
fn read_first_u32<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    ifd: &Ifd,
    tag: u16,
) -> Result<Option<u32>, TiffError> {
    let Some(entry) = ifd.entry(tag) else {
        return Ok(None);
    };
    Ok(tiff.read_u32s(entry)?.first().copied())
}

fn seconds_to_duration(seconds: Rational) -> Option<Duration> {
    Duration::try_from_secs_f64(seconds.to_f64()?).ok()
}
