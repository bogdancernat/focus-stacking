//! Reads the capture settings and drive mode of a RAW file.

use std::fs::File;
use std::io::{BufReader, Read, Seek};
use std::path::Path;
use std::time::Duration;

use super::capture_info_error::CaptureInfoError;
use super::capture_time::CaptureTime;
use super::drive_mode::DriveMode;
use crate::raster::Orientation;
use crate::raw::orf_metadata;
use crate::tiff_tags::{Ifd, Rational, TiffError, TiffReader};

/// `Make` in IFD 0: the camera maker (Exif 2.32 spec, section 4.6.4).
const MAKE_TAG: u16 = 0x010F;

/// `Model` in IFD 0: the camera model (Exif 2.32 spec, section 4.6.4).
const MODEL_TAG: u16 = 0x0110;

/// `FocalLength` in the Exif IFD, in millimetres (Exif 2.32 spec, section 4.6.5).
const FOCAL_LENGTH_TAG: u16 = 0x920A;

/// `LensModel` in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const LENS_MODEL_TAG: u16 = 0xA434;

/// `LensModel` in the maker note's `Equipment` IFD (ExifTool's Olympus tags).
const EQUIPMENT_LENS_MODEL_TAG: u16 = 0x0203;

/// `ExposureTime` in the Exif IFD, in seconds (Exif 2.32 spec, section 4.6.5).
const EXPOSURE_TIME_TAG: u16 = 0x829A;

/// `FNumber` in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const F_NUMBER_TAG: u16 = 0x829D;

/// `PhotographicSensitivity`, formerly `ISOSpeedRatings`, in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const ISO_TAG: u16 = 0x8827;

/// `DateTimeOriginal` in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const DATE_TIME_ORIGINAL_TAG: u16 = 0x9003;

/// `DriveMode` in the maker note's `CameraSettings` IFD: six `u16`s
/// (ExifTool's Olympus tags; see `PLAN.md` §5).
const DRIVE_MODE_TAG: u16 = 0x0600;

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
    /// The camera maker, such as "OM Digital Solutions", if recorded.
    pub make: Option<String>,
    /// The camera model, such as "E-M1MarkIII", if recorded.
    pub model: Option<String>,
    /// The lens, such as "OLYMPUS M.60mm F2.8 Macro", if recorded.
    pub lens: Option<String>,
    /// The focal length in millimetres, such as 60.0, if recorded.
    pub focal_length_mm: Option<f64>,
    /// How the camera was held, so the frame can be shown upright.
    pub orientation: Orientation,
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
    let exif = orf_metadata::read_exif_ifd(&mut tiff, &ifd0)?;
    let maker_note = orf_metadata::read_maker_note(&mut tiff, &exif)?;
    let camera_settings = orf_metadata::read_camera_settings(&mut tiff, &maker_note)?;

    let exposure = read_first_rational(&mut tiff, &exif, EXPOSURE_TIME_TAG)?;
    let f_number = read_first_rational(&mut tiff, &exif, F_NUMBER_TAG)?;
    Ok(CaptureInfo {
        capture_time: read_capture_time(&mut tiff, &exif)?,
        exposure_time: exposure.and_then(seconds_to_duration),
        f_number: f_number.and_then(Rational::to_f64),
        iso: read_first_u32(&mut tiff, &exif, ISO_TAG)?,
        drive_mode: read_drive_mode(&mut tiff, &camera_settings)?,
        make: read_text(&mut tiff, &ifd0, MAKE_TAG),
        model: read_text(&mut tiff, &ifd0, MODEL_TAG),
        lens: read_lens(&mut tiff, &exif, &maker_note),
        focal_length_mm: read_focal_length(&mut tiff, &exif),
        orientation: orf_metadata::read_orientation(&mut tiff, &ifd0),
    })
}

/// The lens from the Exif IFD, or else from the Olympus maker note.
fn read_lens<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    exif: &Ifd,
    maker_note: &Ifd,
) -> Option<String> {
    if let Some(lens) = read_text(tiff, exif, LENS_MODEL_TAG) {
        return Some(lens);
    }
    let equipment = orf_metadata::read_equipment(tiff, maker_note)
        .inspect_err(|error| tracing::debug!("Cannot read the Equipment IFD: {error}"))
        .ok()??;
    read_text(tiff, &equipment, EQUIPMENT_LENS_MODEL_TAG)
}

// The descriptive tags below are only shown and copied to exports, so a damaged one
// reads as absent instead of making the whole frame unreadable.

fn read_focal_length<R: Read + Seek>(tiff: &mut TiffReader<R>, exif: &Ifd) -> Option<f64> {
    read_first_rational(tiff, exif, FOCAL_LENGTH_TAG)
        .inspect_err(|error| tracing::debug!("Cannot read the focal length: {error}"))
        .ok()??
        .to_f64()
}

/// Reads an optional text tag, without surrounding spaces. Empty text counts as absent.
fn read_text<R: Read + Seek>(tiff: &mut TiffReader<R>, ifd: &Ifd, tag: u16) -> Option<String> {
    let entry = ifd.entry(tag)?;
    let text = tiff
        .read_ascii(entry)
        .inspect_err(|error| tracing::debug!("Cannot read tag {tag:#06x}: {error}"))
        .ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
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

fn read_drive_mode<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    camera_settings: &Ifd,
) -> Result<DriveMode, CaptureInfoError> {
    let entry = camera_settings
        .entry(DRIVE_MODE_TAG)
        .ok_or(CaptureInfoError::MissingTag("DriveMode"))?;
    let values = tiff.read_u16s(entry)?;
    Ok(DriveMode::from_values(&values))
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

#[cfg(test)]
mod tests;
