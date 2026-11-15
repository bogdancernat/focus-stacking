//! Focus stacking engine.
//!
//! This crate has no GUI code. It holds RAW decoding, grouping, alignment,
//! GPU stacking and export, so it can be tested and driven from a CLI.
//!
//! Long-running functions take a [`JobContext`], so callers can follow their
//! progress and cancel them.

mod job;
mod raster;
mod raw;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "capture metadata parsing (task 1.3) is its first user"
    )
)]
mod tiff_tags;

pub use job::{CancelToken, Cancelled, JobContext, Progress, Stage};
pub use raster::{ImageSize, LinearImage, PixelBufferLengthError};
pub use raw::{FolderScanError, find_raw_files};

/// Human-readable application name, shared by the GUI and the CLI.
pub const APP_NAME: &str = "Focus Stacker";

/// Version of the engine, taken from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
