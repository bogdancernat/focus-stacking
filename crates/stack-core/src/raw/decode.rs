//! Decoding a RAW file's sensor data into a linear RGB image, with rawler.

use std::any::Any;
use std::panic;
use std::panic::UnwindSafe;
use std::path::Path;
use std::time::Instant;

use rawler::RawlerError;
use rawler::imgop::develop::{Intermediate, ProcessingStep, RawDevelop};
use rawler::pixarray::RgbF32;

use crate::raster::{ImageSize, LinearImage, PixelBufferLengthError};

/// rawler's default development steps without the final `SRgb` gamma curve,
/// because stacking needs linear light.
const DEVELOP_STEPS: [ProcessingStep; 7] = [
    ProcessingStep::Rescale,
    ProcessingStep::Demosaic,
    ProcessingStep::FujiRotate,
    ProcessingStep::CropActiveArea,
    ProcessingStep::WhiteBalance,
    ProcessingStep::Calibrate,
    ProcessingStep::CropDefault,
];

/// Alpha of every decoded pixel: [`LinearImage`] keeps alpha unused, at 1.0.
const OPAQUE: f32 = 1.0;

/// Error returned when a RAW file cannot be decoded into an image.
#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    /// The file could not be read, or its camera or format is not supported.
    #[error("cannot read RAW data")]
    Read(#[source] RawlerError),
    /// The sensor data could not be demosaiced or color-corrected.
    #[error("cannot develop RAW data")]
    Develop(#[source] RawlerError),
    /// The sensor gave a monochrome or four-color image, not an RGB one.
    #[error("the decoded image has {channels} color channels instead of 3")]
    NotRgb {
        /// Number of color channels the decoder produced.
        channels: usize,
    },
    /// The decoded image is wider or taller than [`ImageSize`] can hold.
    #[error("the decoded image is too large: {width}×{height}")]
    TooLarge {
        /// Width reported by the decoder.
        width: usize,
        /// Height reported by the decoder.
        height: usize,
    },
    /// The decoder returned fewer or more pixels than its image size needs.
    #[error("the decoder returned a malformed pixel buffer")]
    PixelBuffer(#[from] PixelBufferLengthError),
    /// The decoder panicked on this file.
    #[error("the RAW decoder crashed: {message}")]
    DecoderPanicked {
        /// The panic message.
        message: String,
    },
}

/// Decodes the RAW file at `path` into a linear image.
///
/// Demosaics the sensor data, applies the camera's as-shot white balance and its
/// color matrix, and crops to the default image area. The result has linear sRGB
/// primaries. Values are never negative and mostly within `0.0..=1.0`, but rawler's
/// highlight recovery can leave blown highlights above 1.0.
/// The camera's orientation is not applied.
///
/// # Errors
///
/// Returns [`DecodeError`] when the file cannot be read, its camera is not
/// supported, or decoding fails. A panic inside the decoder is returned as
/// [`DecodeError::DecoderPanicked`].
pub fn decode_raw(path: &Path) -> Result<LinearImage, DecodeError> {
    let started = Instant::now();
    let rgb = catch_decoder_panic(|| develop(path))??;
    let image = to_linear_image(rgb)?;
    tracing::info!(
        "{}: decoded {} RAW in {:.0?}",
        path.display(),
        image.size(),
        started.elapsed()
    );
    Ok(image)
}

fn develop(path: &Path) -> Result<RgbF32, DecodeError> {
    let raw = rawler::decode_file(path).map_err(DecodeError::Read)?;
    let developed = RawDevelop::new_with(&DEVELOP_STEPS)
        .develop_intermediate(&raw)
        .map_err(DecodeError::Develop)?;
    match developed {
        Intermediate::ThreeColor(rgb) => Ok(rgb),
        Intermediate::Monochrome(_) => Err(DecodeError::NotRgb { channels: 1 }),
        Intermediate::FourColor(_) => Err(DecodeError::NotRgb { channels: 4 }),
    }
}

/// Widens rawler's RGB pixels to RGBA, with an opaque alpha.
fn to_linear_image(rgb: RgbF32) -> Result<LinearImage, DecodeError> {
    let too_large = || DecodeError::TooLarge {
        width: rgb.width,
        height: rgb.height,
    };
    let width = u32::try_from(rgb.width).map_err(|_| too_large())?;
    let height = u32::try_from(rgb.height).map_err(|_| too_large())?;

    let mut pixels = Vec::with_capacity(rgb.data.len() * LinearImage::CHANNELS);
    let rgba = rgb
        .data
        .iter()
        .flat_map(|&[red, green, blue]| [red, green, blue, OPAQUE]);
    pixels.extend(rgba);
    Ok(LinearImage::from_pixels(
        ImageSize::new(width, height),
        pixels,
    )?)
}

/// Runs `decode`, turning a panic inside it into an error.
///
/// rawler still panics (`todo!()`, `unimplemented!()`) on sensor layouts it doesn't
/// handle, and one bad file must never crash the app.
fn catch_decoder_panic<T>(decode: impl FnOnce() -> T + UnwindSafe) -> Result<T, DecodeError> {
    panic::catch_unwind(decode).map_err(|payload| {
        let message = panic_message(payload.as_ref());
        tracing::error!("RAW decoder panicked: {message}");
        DecodeError::DecoderPanicked { message }
    })
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        return (*message).to_owned();
    }
    if let Some(message) = payload.downcast_ref::<String>() {
        return message.clone();
    }
    "no message".to_owned()
}
