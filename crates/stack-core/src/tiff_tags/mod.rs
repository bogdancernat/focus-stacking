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
