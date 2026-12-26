//! What can go wrong while caching a result or reading one back.

use std::io;
use std::path::PathBuf;

/// Error returned when a result can't be written to the cache or read from it.
#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    /// A frame's file details couldn't be read, so the cache key is unknown.
    #[error("cannot read the file details of {}", path.display())]
    FrameMetadata {
        /// The frame's file.
        path: PathBuf,
        /// Why it couldn't be read.
        #[source]
        source: io::Error,
    },
    /// The cache folder couldn't be created.
    #[error("cannot create the cache folder {}", path.display())]
    CreateFolder {
        /// The folder.
        path: PathBuf,
        /// Why it couldn't be created.
        #[source]
        source: io::Error,
    },
    /// The result couldn't be written, e.g. because the disk is full.
    #[error("cannot write the cached result")]
    Write(#[source] io::Error),
    /// The result couldn't be read, e.g. because it was deleted.
    #[error("cannot read the cached result")]
    Read(#[source] io::Error),
    /// The result couldn't be deleted, e.g. because of the folder's permissions.
    #[error("cannot delete the cached result")]
    Remove(#[source] io::Error),
    /// A result's thumbnail couldn't be written, e.g. because the disk is full.
    #[error("cannot write the cached thumbnail")]
    WriteThumbnail(#[source] image::ImageError),
    /// A result's thumbnail isn't a PNG that can be read, e.g. after a crash.
    #[error("the cached thumbnail is damaged")]
    DamagedThumbnail(#[source] image::ImageError),
    /// The file saying how a result's frames line up with it can't be understood.
    #[error("the cached frame placements are damaged")]
    DamagedPlacements,
    /// The file holding a result's retouches can't be understood, or is of another result.
    #[error("the cached retouches are damaged")]
    DamagedRetouches,
    /// The file isn't a cached result in a layout this version knows.
    #[error("the cached result is in an unknown format")]
    UnknownFormat,
    /// The file is shorter or longer than its header says, e.g. after a crash.
    #[error("the cached result is damaged: expected {expected} bytes, found {actual}")]
    WrongLength {
        /// The length the header implies.
        expected: u64,
        /// The file's real length.
        actual: u64,
    },
}
