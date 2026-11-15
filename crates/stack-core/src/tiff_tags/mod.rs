//! Reads TIFF tags from ORF files, seeking to only the bytes it needs.

mod byte_order;
mod field_type;
mod ifd;
mod ifd_entry;
mod ifd_location;
mod rational;
mod tiff_error;
mod tiff_header;
mod tiff_reader;
mod value_decoding;

pub(crate) use byte_order::ByteOrder;
pub use field_type::FieldType;
pub(crate) use ifd::Ifd;
pub(crate) use ifd_entry::{IfdEntry, ValueData};
pub(crate) use ifd_location::{IfdLayout, IfdLocation};
pub(crate) use rational::Rational;
pub use tiff_error::TiffError;
pub(crate) use tiff_reader::TiffReader;
