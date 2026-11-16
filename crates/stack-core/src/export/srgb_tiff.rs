//! Writing a linear image as a 16-bit sRGB TIFF, losslessly compressed, with an sRGB ICC
//! profile and the source frame's capture metadata.

use std::fs::File;
use std::io;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

use rayon::iter::{IndexedParallelIterator, ParallelIterator};
use rayon::slice::{ParallelSlice, ParallelSliceMut};
use tiff::Directory;
use tiff::encoder::colortype::RGB16;
use tiff::encoder::{Compression, DeflateLevel, Predictor, TiffEncoder};
use tiff::tags::{Tag, Type};

use super::tiff_metadata;
use crate::grouping::CaptureInfo;
use crate::raster::{LinearImage, srgb};

/// A compact sRGB ICC profile (480 bytes), so apps know the file is sRGB.
/// From saucecontrol's Compact ICC Profiles, released under CC0 (see `assets/sRGB-v4-CC0.txt`).
const SRGB_PROFILE: &[u8] = include_bytes!("../../assets/sRGB-v4.icc");

/// Samples per pixel in the file: red, green, blue. Alpha is dropped.
const RGB_CHANNELS: usize = 3;

/// Error returned when an image cannot be saved as a TIFF file.
#[derive(Debug, thiserror::Error)]
pub enum TiffExportError {
    /// The file could not be created.
    #[error("cannot create the file")]
    Create(#[source] io::Error),
    /// The image could not be encoded as TIFF.
    #[error("cannot encode the TIFF image")]
    Encode(#[from] tiff::TiffError),
    /// The encoded data could not be written to disk.
    #[error("cannot write the file")]
    Write(#[source] io::Error),
}

/// Saves `image` at `path` as a 16-bit sRGB TIFF, replacing any existing file.
///
/// Values are encoded with the sRGB curve and clipped to `0.0..=1.0`. The data is
/// compressed losslessly with Deflate and a horizontal predictor, and the file
/// embeds an sRGB ICC profile. Alpha is not saved.
///
/// The file names this app as its software. With `capture`, the settings of the frame
/// the image came from, it also carries that frame's capture time, camera, lens and
/// exposure, as Exif. Text that isn't plain ASCII is left out.
///
/// # Errors
///
/// Returns [`TiffExportError`] when the file cannot be created or written,
/// or the encoder rejects the image.
pub fn write_tiff(
    image: &LinearImage,
    capture: Option<&CaptureInfo>,
    path: &Path,
) -> Result<(), TiffExportError> {
    let started = Instant::now();
    let samples = to_srgb16(image);

    let file = File::create(path).map_err(TiffExportError::Create)?;
    let mut writer = BufWriter::new(file);
    encode(&mut writer, image, capture, &samples)?;
    writer.flush().map_err(TiffExportError::Write)?;

    tracing::info!(
        "{}: wrote {} TIFF in {:.0?}",
        path.display(),
        image.size(),
        started.elapsed()
    );
    Ok(())
}

fn encode(
    writer: &mut BufWriter<File>,
    image: &LinearImage,
    capture: Option<&CaptureInfo>,
    samples: &[u16],
) -> Result<(), TiffExportError> {
    let size = image.size();
    let mut tiff = TiffEncoder::new(writer)?
        .with_compression(Compression::Deflate(DeflateLevel::Balanced))
        // Storing each sample's difference from its left neighbour makes photos compress much better.
        .with_predictor(Predictor::Horizontal);
    // Written first: the image's directory borrows the encoder until its data is written.
    let exif = match capture {
        Some(capture) => Some((capture, tiff_metadata::write_exif_ifd(&mut tiff, capture)?)),
        None => None,
    };
    let mut tiff_image = tiff.new_image::<RGB16>(size.width, size.height)?;

    // The TIFF spec types the ICC profile tag as UNDEFINED, which `write_tag` cannot write.
    let directory = tiff_image.encoder();
    let profile = directory.write_entry_bytes(Type::UNDEFINED, SRGB_PROFILE)?;
    directory.extend_from(&Directory::from_iter([(Tag::IccProfile, profile)]));
    tiff_metadata::write_software(directory)?;
    if let Some((capture, exif_ifd)) = exif {
        tiff_metadata::write_camera_tags(directory, capture, exif_ifd)?;
    }

    tiff_image.write_data(samples)?;
    Ok(())
}

/// Encodes the image's RGB values as interleaved 16-bit sRGB samples, in parallel.
fn to_srgb16(image: &LinearImage) -> Vec<u16> {
    let mut samples = vec![0; image.size().pixel_count() * RGB_CHANNELS];
    samples
        .par_chunks_exact_mut(RGB_CHANNELS)
        .zip(image.pixels().par_chunks_exact(LinearImage::CHANNELS))
        .for_each(|(rgb, rgba)| {
            // `zip` stops after red, green and blue, skipping alpha.
            for (sample, &linear) in rgb.iter_mut().zip(rgba) {
                *sample = srgb::encode_u16(linear);
            }
        });
    samples
}
