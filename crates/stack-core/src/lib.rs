//! Focus stacking engine.
//!
//! This crate has no GUI code. It holds RAW decoding, grouping, alignment,
//! GPU stacking and export, so it can be tested and driven from a CLI.
//!
//! Long-running functions take a [`JobContext`], so callers can follow their
//! progress and cancel them.

mod align;
mod byte_size;
mod cache;
mod export;
mod gpu;
mod grouping;
mod job;
mod raster;
mod raw;
mod retouch;
mod stack;
mod tiff_tags;
mod tone_match;

pub use align::{AlignError, Alignment, Homography, Similarity};
pub use byte_size::ByteSize;
pub use cache::{CacheError, CacheKey, CachedResult, ResultCache, ResultHeader};
pub use export::{DepthExportError, TiffExportError, write_depth_png, write_tiff};
pub use gpu::{GpuContext, GpuError, GpuImage, place_frame_on_gpu, stack_frames_on_gpu};
pub use grouping::{
    CaptureInfo, CaptureInfoError, CaptureTime, DriveMode, FocusStack, Frame, FrameGroups,
    FrameScan, ShotNumber, UnreadableFile, group_frames, read_capture_info, scan_frames,
};
pub use job::{CancelToken, Cancelled, JobContext, Progress, Stage};
pub use raster::{
    DisplayLook, ImageSize, LinearImage, Orientation, PixelBufferLengthError, PreviewImage,
};
pub use raw::{
    DecodeError, FolderScanError, OrfMetadataError, PreviewError, decode_raw, find_raw_files,
    read_embedded_preview,
};
pub use retouch::{
    Brush, ChangedArea, ChangedCells, RetouchCanvas, RetouchedTiles, StrokePoint, StrokeSource,
};
pub use stack::{
    AccumulateError, Accumulator, DepthMap, FocusMeasure, FocusSettings, FramePlacements,
    FrameShares, Smoothing, StackError, StackOutput, StackSettings, stack_frames,
};
pub use tiff_tags::{FieldType, TiffError};
pub use tone_match::{ToneCurves, ToneTarget};

/// Human-readable application name, shared by the GUI and the CLI.
pub const APP_NAME: &str = "Focaccia";

/// Version of the engine, taken from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
