//! RAW files: finding them in a folder, navigating their metadata, and reading
//! their embedded previews.

mod embedded_preview;
mod folder_scan;
pub(crate) mod orf_metadata;

pub use embedded_preview::{PreviewError, read_embedded_preview};
pub use folder_scan::{FolderScanError, find_raw_files};
pub use orf_metadata::OrfMetadataError;
