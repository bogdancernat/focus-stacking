//! Saving images to files that other apps can open.

mod srgb_tiff;

pub use srgb_tiff::{TiffExportError, write_tiff};
