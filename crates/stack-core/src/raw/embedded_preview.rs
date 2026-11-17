//! Reads and decodes the preview JPEG that the camera embeds in each ORF.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek};
use std::path::Path;

use image::ImageFormat;

use super::orf_metadata::{self, OrfMetadataError};
use crate::raster::{ImageSize, Orientation, PreviewImage};
use crate::tiff_tags::{IfdEntry, TiffError, TiffReader};

/// `PreviewImageStart` in the maker note's `CameraSettings` IFD: where the JPEG
/// starts, counted from the maker-note start (ExifTool's Olympus tags).
const PREVIEW_START_TAG: u16 = 0x0101;

/// `PreviewImageLength` in the maker note's `CameraSettings` IFD: the JPEG's
/// size in bytes (ExifTool's Olympus tags).
const PREVIEW_LENGTH_TAG: u16 = 0x0102;

/// Error returned when an ORF's embedded preview cannot be read or decoded.
#[derive(Debug, thiserror::Error)]
pub enum PreviewError {
    /// The file could not be opened.
    #[error("cannot open file")]
    Open(#[source] io::Error),

    /// The Exif IFD or the Olympus maker note could not be found or read.
    #[error(transparent)]
    Metadata(#[from] OrfMetadataError),

    /// The preview tags are corrupt, or point outside the file.
    #[error("cannot read the embedded preview")]
    Tiff(#[from] TiffError),

    /// The maker note has no preview, or an empty one.
    #[error("the file has no embedded preview")]
    NoPreview,

    /// The preview bytes are not a valid JPEG.
    #[error("cannot decode the embedded preview")]
    Decode(#[source] image::ImageError),
}

/// Reads the preview JPEG embedded in the ORF at `path`, decodes it to 8-bit sRGB,
/// and turns it upright as the camera was held.
///
/// This is much faster than decoding the RAW data, so it suits thumbnails and
/// quick previews. Only the maker note and the JPEG are read from the file.
///
/// # Errors
///
/// Returns an error if the file cannot be opened, has no readable preview, or
/// the preview is not a valid JPEG.
pub fn read_embedded_preview(path: &Path) -> Result<PreviewImage, PreviewError> {
    let file = File::open(path).map_err(PreviewError::Open)?;
    let (jpeg, orientation) = read_preview_jpeg(BufReader::new(file))?;
    let preview = decode_jpeg(&jpeg)?;
    // The camera stores the preview in the sensor's landscape layout. One that is
    // already taller than wide was turned upright when it was made.
    let size = preview.size();
    if orientation.swaps_sides() && size.height > size.width {
        return Ok(preview);
    }
    Ok(preview.upright(orientation))
}

/// Reads the preview's JPEG bytes, and how the camera was held.
fn read_preview_jpeg<R: Read + Seek>(source: R) -> Result<(Vec<u8>, Orientation), PreviewError> {
    let mut tiff = TiffReader::new(source)?;
    let ifd0 = tiff.read_first_ifd()?;
    let orientation = orf_metadata::read_orientation(&mut tiff, &ifd0);
    let exif = orf_metadata::read_exif_ifd(&mut tiff, &ifd0)?;
    let maker_note = orf_metadata::read_maker_note(&mut tiff, &exif)?;
    let camera_settings = orf_metadata::read_camera_settings(&mut tiff, &maker_note)?;
    let (Some(start_entry), Some(length_entry)) = (
        camera_settings.entry(PREVIEW_START_TAG),
        camera_settings.entry(PREVIEW_LENGTH_TAG),
    ) else {
        return Err(PreviewError::NoPreview);
    };

    let start = read_first_u32(&mut tiff, start_entry)?;
    let length = read_first_u32(&mut tiff, length_entry)?;
    if length == 0 {
        return Err(PreviewError::NoPreview);
    }
    // Like every offset in the maker note, the start counts from the maker-note start.
    let position = start_entry.layout.position_of(start);
    let jpeg = tiff.read_bytes_at(position, u64::from(length))?;
    Ok((jpeg, orientation))
}

fn read_first_u32<R: Read + Seek>(
    tiff: &mut TiffReader<R>,
    entry: &IfdEntry,
) -> Result<u32, PreviewError> {
    let values = tiff.read_u32s(entry)?;
    values.first().copied().ok_or(PreviewError::NoPreview)
}

fn decode_jpeg(jpeg: &[u8]) -> Result<PreviewImage, PreviewError> {
    let decoded = image::load_from_memory_with_format(jpeg, ImageFormat::Jpeg)
        .map_err(PreviewError::Decode)?;
    let rgba = decoded.into_rgba8();
    let size = ImageSize::new(rgba.width(), rgba.height());
    let preview = PreviewImage::from_pixels(size, rgba.into_raw())
        .expect("an RgbaImage always holds width × height × 4 bytes");
    Ok(preview)
}
