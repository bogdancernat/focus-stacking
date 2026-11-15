//! Reads TIFF IFDs and tag values from a seekable source.

use std::io::{Read, Seek, SeekFrom};

use super::field_type::FieldType;
use super::ifd::Ifd;
use super::ifd_entry::{ENTRY_LEN, IfdEntry, ValueData};
use super::ifd_location::IfdLocation;
use super::rational::Rational;
use super::tiff_error::TiffError;
use super::tiff_header::{HEADER_LEN, parse_header};
use super::value_decoding;

/// Size of the entry count that starts every IFD, in bytes (TIFF 6.0 spec, section 2).
const ENTRY_COUNT_LEN: u64 = 2;

/// Reads TIFF structure by seeking to only the bytes it needs.
///
/// An ORF is about 17 MB, but its metadata is a few kilobytes, so the file is
/// never read as a whole. Wrap a `File` in a `BufReader`, since each read is small.
#[derive(Debug)]
pub(crate) struct TiffReader<R> {
    source: R,
    file_length: u64,
}

impl<R: Read + Seek> TiffReader<R> {
    /// Wraps `source`, which should start with a TIFF or ORF header.
    ///
    /// # Errors
    ///
    /// Returns [`TiffError::Io`] if the source cannot seek to find its length.
    pub(crate) fn new(mut source: R) -> Result<Self, TiffError> {
        let file_length = source.seek(SeekFrom::End(0))?;
        Ok(Self {
            source,
            file_length,
        })
    }

    /// Reads the header, then the first IFD (IFD 0), which holds the Exif pointer.
    ///
    /// # Errors
    ///
    /// Returns an error if the header is not a TIFF or ORF header, or the IFD cannot be read.
    pub(crate) fn read_first_ifd(&mut self) -> Result<Ifd, TiffError> {
        let header: [u8; HEADER_LEN] = self.read_array(0)?;
        let location = parse_header(header)?;
        self.read_ifd(location)
    }

    /// Reads the IFD at `location`.
    ///
    /// # Errors
    ///
    /// Returns an error if the IFD lies outside the file or cannot be read.
    pub(crate) fn read_ifd(&mut self, location: IfdLocation) -> Result<Ifd, TiffError> {
        let count_bytes: [u8; 2] = self.read_array(location.position)?;
        let entry_count = location.layout.byte_order.decode_u16(count_bytes);
        let mut entry_bytes = vec![0; usize::from(entry_count) * ENTRY_LEN];
        let entries_position = location.position.saturating_add(ENTRY_COUNT_LEN);
        self.read_exact_at(entries_position, &mut entry_bytes)?;
        Ok(Ifd::parse(&entry_bytes, location.layout))
    }

    /// Reads the IFD that `entry` points to, such as the Exif IFD or a maker-note sub-IFD.
    ///
    /// The offset counts from the same base as the entry's own IFD.
    ///
    /// # Errors
    ///
    /// Returns an error if the entry holds no offset, or the IFD cannot be read.
    pub(crate) fn read_sub_ifd(&mut self, entry: &IfdEntry) -> Result<Ifd, TiffError> {
        let offsets = self.read_u32s(entry)?;
        let Some(&offset) = offsets.first() else {
            return Err(TiffError::MissingSubIfdOffset { tag: entry.tag });
        };
        let layout = entry.layout;
        self.read_ifd(IfdLocation {
            position: layout.position_of(offset),
            layout,
        })
    }

    /// Reads the values of a `SHORT` entry.
    ///
    /// # Errors
    ///
    /// Returns an error if the entry has another type, or its values cannot be read.
    pub(crate) fn read_u16s(&mut self, entry: &IfdEntry) -> Result<Vec<u16>, TiffError> {
        entry.check_type(&[FieldType::Short], "short")?;
        let bytes = self.value_bytes(entry)?;
        Ok(value_decoding::decode_u16s(&bytes, entry.layout.byte_order))
    }

    /// Reads the values of a `SHORT`, `LONG` or `IFD` entry, widened to `u32`.
    ///
    /// The TIFF spec lets writers choose `SHORT` or `LONG` for many tags, so both are accepted.
    ///
    /// # Errors
    ///
    /// Returns an error if the entry has another type, or its values cannot be read.
    pub(crate) fn read_u32s(&mut self, entry: &IfdEntry) -> Result<Vec<u32>, TiffError> {
        let allowed = [FieldType::Short, FieldType::Long, FieldType::Ifd];
        entry.check_type(&allowed, "short, long or ifd")?;
        let bytes = self.value_bytes(entry)?;
        let order = entry.layout.byte_order;
        let values = match entry.field_type {
            FieldType::Short => value_decoding::decode_u16s(&bytes, order)
                .into_iter()
                .map(u32::from)
                .collect(),
            _ => value_decoding::decode_u32s(&bytes, order),
        };
        Ok(values)
    }

    /// Reads the values of a `RATIONAL` entry.
    ///
    /// # Errors
    ///
    /// Returns an error if the entry has another type, or its values cannot be read.
    pub(crate) fn read_rationals(&mut self, entry: &IfdEntry) -> Result<Vec<Rational>, TiffError> {
        entry.check_type(&[FieldType::Rational], "rational")?;
        let bytes = self.value_bytes(entry)?;
        Ok(value_decoding::decode_rationals(
            &bytes,
            entry.layout.byte_order,
        ))
    }

    /// Reads the text of an `ASCII` entry, up to its first NUL byte.
    ///
    /// # Errors
    ///
    /// Returns an error if the entry has another type, or its value cannot be read.
    pub(crate) fn read_ascii(&mut self, entry: &IfdEntry) -> Result<String, TiffError> {
        entry.check_type(&[FieldType::Ascii], "ascii")?;
        let bytes = self.value_bytes(entry)?;
        Ok(value_decoding::decode_ascii(&bytes))
    }

    /// Reads `length` raw bytes at file position `position`.
    ///
    /// # Errors
    ///
    /// Returns [`TiffError::OutOfBounds`] if the range is not inside the file,
    /// or [`TiffError::Io`] if reading fails.
    pub(crate) fn read_bytes_at(
        &mut self,
        position: u64,
        length: u64,
    ) -> Result<Vec<u8>, TiffError> {
        // Checked before allocating, so a corrupt length cannot request gigabytes.
        self.check_bounds(position, length)?;
        let Ok(buffer_len) = usize::try_from(length) else {
            return Err(self.out_of_bounds(position, length));
        };
        let mut buffer = vec![0; buffer_len];
        self.read_exact_at(position, &mut buffer)?;
        Ok(buffer)
    }

    /// The raw bytes of an entry's values.
    fn value_bytes(&mut self, entry: &IfdEntry) -> Result<Vec<u8>, TiffError> {
        match entry.data {
            ValueData::Inline(field) => {
                let mut bytes = field.to_vec();
                // Inline values are at most 4 bytes; the rest of the field is padding.
                bytes.truncate(usize::try_from(entry.byte_len()).unwrap_or(usize::MAX));
                Ok(bytes)
            }
            ValueData::At(position) => self.read_bytes_at(position, entry.byte_len()),
        }
    }

    fn read_array<const N: usize>(&mut self, position: u64) -> Result<[u8; N], TiffError> {
        let mut buffer = [0; N];
        self.read_exact_at(position, &mut buffer)?;
        Ok(buffer)
    }

    fn read_exact_at(&mut self, position: u64, buffer: &mut [u8]) -> Result<(), TiffError> {
        let length = u64::try_from(buffer.len()).unwrap_or(u64::MAX);
        self.check_bounds(position, length)?;
        self.source.seek(SeekFrom::Start(position))?;
        self.source.read_exact(buffer)?;
        Ok(())
    }

    fn check_bounds(&self, position: u64, length: u64) -> Result<(), TiffError> {
        let end = position.checked_add(length);
        if end.is_some_and(|end| end <= self.file_length) {
            Ok(())
        } else {
            Err(self.out_of_bounds(position, length))
        }
    }

    fn out_of_bounds(&self, position: u64, length: u64) -> TiffError {
        TiffError::OutOfBounds {
            position,
            length,
            file_length: self.file_length,
        }
    }
}

#[cfg(test)]
mod tests;
