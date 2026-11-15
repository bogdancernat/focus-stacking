//! RAW files: finding them in a folder, navigating their metadata, reading
//! their embedded previews, and decoding their sensor data.

mod decode;
mod embedded_preview;
mod folder_scan;
pub(crate) mod orf_metadata;

pub use decode::{DecodeError, decode_raw};
pub use embedded_preview::{PreviewError, read_embedded_preview};
pub use folder_scan::{FolderScanError, find_raw_files};
pub use orf_metadata::OrfMetadataError;
