//! Errors from reading TIFF structure.

use std::io;

use super::field_type::FieldType;

/// Error returned when TIFF structure or tag values cannot be read.
#[derive(Debug, thiserror::Error)]
pub(crate) enum TiffError {
    /// Reading or seeking the underlying file failed.
    #[error("cannot read tiff data")]
    Io(#[from] io::Error),

    /// The file does not start with `II` or `MM`.
    #[error("not a tiff file: unknown byte order mark {0:?}")]
    UnknownByteOrder([u8; 2]),

    /// The header holds neither the TIFF nor an Olympus magic number.
    #[error("not a tiff file: unknown magic number {0:#06x}")]
    UnknownMagic(u16),

    /// An offset or length points outside the file, as in corrupt or truncated files.
    #[error("{length} bytes at offset {position} lie outside the {file_length}-byte file")]
    OutOfBounds {
        /// Where the read would start.
        position: u64,
        /// How many bytes the read needs.
        length: u64,
        /// The size of the whole file.
        file_length: u64,
    },

    /// A tag holds a different type than the caller asked for.
    #[error("tag {tag:#06x} has type {actual:?}, expected {expected}")]
    UnexpectedType {
        /// The tag being read.
        tag: u16,
        /// The type stored in the file.
        actual: FieldType,
        /// The types the caller accepts.
        expected: &'static str,
    },

    /// A tag that should point to a sub-IFD holds no values.
    #[error("tag {tag:#06x} holds no sub-ifd offset")]
    MissingSubIfdOffset {
        /// The tag being read.
        tag: u16,
    },
}
