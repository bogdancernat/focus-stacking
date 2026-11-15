//! A RAW file together with its capture info.

use std::path::PathBuf;

use super::capture_info::CaptureInfo;

/// One RAW file and the capture info read from its metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// The RAW file.
    pub path: PathBuf,
    /// Its capture settings and drive mode.
    pub info: CaptureInfo,
}
