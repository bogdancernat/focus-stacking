//! The metadata an exported TIFF carries: how its source frame was shot, and which
//! app made it, so photo libraries show and sort it like the camera's own files.

use std::io::{Seek, Write};
use std::time::Duration;

use tiff::encoder::{DirectoryEncoder, Rational, TiffEncoder, TiffKindStandard};
use tiff::tags::{Tag, Type};
use tiff::{Directory, TiffResult};

use crate::grouping::CaptureInfo;

// The tiff crate names only a few Exif tags, so the others are written by number.

/// `ExposureTime` in the Exif IFD, in seconds (Exif 2.32 spec, section 4.6.5).
const EXPOSURE_TIME_TAG: Tag = Tag::Unknown(0x829A);

/// `FNumber` in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const F_NUMBER_TAG: Tag = Tag::Unknown(0x829D);

/// `PhotographicSensitivity`, formerly `ISOSpeedRatings`, in the Exif IFD (Exif 2.32
/// spec, section 4.6.5).
const ISO_TAG: Tag = Tag::Unknown(0x8827);

/// `DateTimeOriginal` in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const DATE_TIME_ORIGINAL_TAG: Tag = Tag::Unknown(0x9003);

/// `FocalLength` in the Exif IFD, in millimetres (Exif 2.32 spec, section 4.6.5).
const FOCAL_LENGTH_TAG: Tag = Tag::Unknown(0x920A);

/// `LensModel` in the Exif IFD (Exif 2.32 spec, section 4.6.5).
const LENS_MODEL_TAG: Tag = Tag::Unknown(0xA434);

/// `ExifVersion`'s value: 2.32, the spec the tags above come from.
const EXIF_VERSION: &[u8; 4] = b"0232";

/// Denominator of f-numbers and focal lengths: tenths, as cameras record them,
/// e.g. 28/10 for f/2.8.
const TENTHS: u32 = 10;

const NANOS_PER_SECOND: u128 = 1_000_000_000;

const MILLIS_PER_SECOND: u128 = 1_000;

/// Writes an Exif IFD describing how `capture` was shot, outside the chain of image
/// IFDs. Returns its offset, for the image IFD to point to.
pub(super) fn write_exif_ifd<W: Write + Seek>(
    tiff: &mut TiffEncoder<W>,
    capture: &CaptureInfo,
) -> TiffResult<u32> {
    let mut exif = tiff.extra_directory()?;
    // The tiff spec types ExifVersion as UNDEFINED, which `write_tag` cannot write.
    let version = exif.write_entry_bytes(Type::UNDEFINED, EXIF_VERSION)?;
    exif.extend_from(&Directory::from_iter([(Tag::ExifVersion, version)]));
    let capture_time = capture.capture_time.to_exif();
    exif.write_tag(DATE_TIME_ORIGINAL_TAG, capture_time.as_str())?;
    if let Some(exposure) = capture.exposure_time.and_then(exposure_rational) {
        exif.write_tag(EXPOSURE_TIME_TAG, exposure)?;
    }
    if let Some(f_number) = capture.f_number.and_then(tenths) {
        exif.write_tag(F_NUMBER_TAG, f_number)?;
    }
    if let Some(iso) = capture.iso {
        // Exif 2.3 writes 65535 for any higher ISO.
        exif.write_tag(ISO_TAG, u16::try_from(iso).unwrap_or(u16::MAX))?;
    }
    if let Some(focal_length) = capture.focal_length_mm.and_then(tenths) {
        exif.write_tag(FOCAL_LENGTH_TAG, focal_length)?;
    }
    if let Some(lens) = capture.lens.as_deref().and_then(ascii) {
        exif.write_tag(LENS_MODEL_TAG, lens)?;
    }
    Ok(exif.finish_with_offsets()?.offset)
}

/// Names this app and its version as the image's `Software`.
pub(super) fn write_software<W: Write + Seek>(
    image: &mut DirectoryEncoder<'_, W, TiffKindStandard>,
) -> TiffResult<()> {
    let software = format!("{} {}", crate::APP_NAME, crate::VERSION);
    image.write_tag(Tag::Software, software.as_str())
}

/// Writes the camera, capture time and orientation of `capture` to the image IFD, and
/// points it to the Exif IFD at `exif_ifd`.
pub(super) fn write_camera_tags<W: Write + Seek>(
    image: &mut DirectoryEncoder<'_, W, TiffKindStandard>,
    capture: &CaptureInfo,
    exif_ifd: u32,
) -> TiffResult<()> {
    image.write_tag(Tag::ExifDirectory, exif_ifd)?;
    // The pixels stay as the sensor stored them, like the camera's own files; photo
    // apps turn them upright by this tag.
    image.write_tag(Tag::Orientation, capture.orientation.to_exif())?;
    // Apps that ignore Exif fall back to `DateTime`, so it carries the capture time too.
    image.write_tag(Tag::DateTime, capture.capture_time.to_exif().as_str())?;
    if let Some(make) = capture.make.as_deref().and_then(ascii) {
        image.write_tag(Tag::Make, make)?;
    }
    if let Some(model) = capture.model.as_deref().and_then(ascii) {
        image.write_tag(Tag::Model, model)?;
    }
    Ok(())
}

/// `text`, if a TIFF `ASCII` tag can hold it. The tiff crate rejects anything else,
/// which would fail the whole export over one descriptive tag.
fn ascii(text: &str) -> Option<&str> {
    let fits = text.is_ascii() && !text.contains('\0');
    if !fits {
        tracing::debug!("Leaving {text:?} out of the TIFF: it isn't plain ASCII");
    }
    fits.then_some(text)
}

/// `value` in tenths, such as 28/10 for 2.8. `None` unless it is at least 0.05.
fn tenths(value: f64) -> Option<Rational> {
    let scaled = (value * f64::from(TENTHS)).round();
    // The range check, which also rejects NaN, makes the cast exact.
    if !(1.0..=f64::from(u32::MAX)).contains(&scaled) {
        return None;
    }
    Some(Rational {
        n: scaled as u32,
        d: TENTHS,
    })
}

/// A shutter speed as a fraction of seconds. Exact for speeds such as 1/8000 s, whose
/// denominator divides a billion; to the nanosecond otherwise.
fn exposure_rational(time: Duration) -> Option<Rational> {
    // Past about 4 s, nanoseconds overflow 32 bits; milliseconds are plenty there.
    reduced(time.as_nanos(), NANOS_PER_SECOND)
        .or_else(|| reduced(time.as_millis(), MILLIS_PER_SECOND))
}

/// `numerator / denominator` in lowest terms, if it isn't zero and both fit 32 bits.
fn reduced(numerator: u128, denominator: u128) -> Option<Rational> {
    if numerator == 0 {
        return None;
    }
    let divisor = greatest_common_divisor(numerator, denominator);
    Some(Rational {
        n: u32::try_from(numerator / divisor).ok()?,
        d: u32::try_from(denominator / divisor).ok()?,
    })
}

fn greatest_common_divisor(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
mod tests;
