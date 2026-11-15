//! One 12-byte IFD entry: a tag, and its values or where to find them.

use super::field_type::FieldType;
use super::ifd_location::IfdLayout;
use super::tiff_error::TiffError;

/// Size of one IFD entry, in bytes (TIFF 6.0 spec, section 2).
pub(crate) const ENTRY_LEN: usize = 12;

/// Values of up to this many bytes are stored inside the entry instead of at
/// an offset (TIFF 6.0 spec, section 2).
const INLINE_VALUE_LEN: u64 = 4;

/// Where an entry's values are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ValueData {
    /// The entry's own 4-byte value field. Values are left-aligned and padded.
    Inline([u8; 4]),
    /// The file position where the values start.
    At(u64),
}

/// One tag of an IFD, with everything needed to read its values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct IfdEntry {
    /// The tag number, such as `0x8769` for the Exif IFD pointer.
    pub(crate) tag: u16,
    /// The type of each value.
    pub(crate) field_type: FieldType,
    /// The number of values, not bytes.
    pub(crate) count: u32,
    /// Encoding of the values, and the base of any sub-IFD offset they hold.
    pub(crate) layout: IfdLayout,
    /// Where the values are stored.
    pub(crate) data: ValueData,
}

impl IfdEntry {
    /// Parses one raw entry from an IFD with the given layout.
    ///
    /// Returns `None` for an unknown field type. The TIFF spec tells readers to skip such entries.
    pub(crate) fn parse(raw: [u8; ENTRY_LEN], layout: IfdLayout) -> Option<Self> {
        let [t0, t1, y0, y1, c0, c1, c2, c3, v0, v1, v2, v3] = raw;
        let order = layout.byte_order;
        let field_type = FieldType::from_code(order.decode_u16([y0, y1]))?;
        let count = order.decode_u32([c0, c1, c2, c3]);
        let value_field = [v0, v1, v2, v3];

        let data = if values_byte_len(count, field_type) <= INLINE_VALUE_LEN {
            ValueData::Inline(value_field)
        } else {
            ValueData::At(layout.position_of(order.decode_u32(value_field)))
        };
        Some(Self {
            tag: order.decode_u16([t0, t1]),
            field_type,
            count,
            layout,
            data,
        })
    }

    /// Total size of the values, in bytes.
    pub(crate) fn byte_len(&self) -> u64 {
        values_byte_len(self.count, self.field_type)
    }

    /// Checks that the entry has one of the `allowed` types.
    ///
    /// # Errors
    ///
    /// Returns [`TiffError::UnexpectedType`], naming `expected`, for any other type.
    pub(crate) fn check_type(
        &self,
        allowed: &[FieldType],
        expected: &'static str,
    ) -> Result<(), TiffError> {
        if allowed.contains(&self.field_type) {
            Ok(())
        } else {
            Err(TiffError::UnexpectedType {
                tag: self.tag,
                actual: self.field_type,
                expected,
            })
        }
    }
}

/// Size of `count` values of `field_type`, in bytes. Cannot overflow: at most 2^32 × 8.
fn values_byte_len(count: u32, field_type: FieldType) -> u64 {
    u64::from(count) * field_type.size_in_bytes()
}
