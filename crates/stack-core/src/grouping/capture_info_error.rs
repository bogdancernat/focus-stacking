//! Errors from reading a frame's capture info.

use std::io;

use crate::raw::OrfMetadataError;
use crate::tiff_tags::TiffError;

/// Error returned when a RAW file's capture info cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum CaptureInfoError {
    /// The file could not be opened.
    #[error("cannot open file")]
    Open(#[source] io::Error),

    /// The Exif IFD or the Olympus maker note could not be found or read.
    #[error(transparent)]
    Metadata(#[from] OrfMetadataError),

    /// A tag value is corrupt or holds an unexpected type.
    #[error("cannot read metadata")]
    Tiff(#[from] TiffError),

    /// A tag that every supported camera writes is missing.
    #[error("missing {0} tag")]
    MissingTag(&'static str),

    /// The capture time is not a valid Exif date and time, as when the camera clock was never set.
    #[error("invalid capture time {0:?}")]
    InvalidCaptureTime(String),
}
