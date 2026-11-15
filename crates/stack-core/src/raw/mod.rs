//! RAW files: finding them in a folder.

mod folder_scan;

pub use folder_scan::{FolderScanError, find_raw_files};
