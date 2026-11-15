//! The data types a TIFF entry can hold.

/// Data type of the values in a TIFF tag.
///
/// Codes 1 to 12 come from the TIFF 6.0 spec, section 2. Code 13 (`IFD`) comes
/// from Adobe's TIFF Technical Note 1; Olympus uses it for maker-note sub-IFDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldType {
    /// 8-bit unsigned integer.
    Byte,
    /// NUL-terminated 7-bit text.
    Ascii,
    /// 16-bit unsigned integer.
    Short,
    /// 32-bit unsigned integer.
    Long,
    /// Two `Long`s: numerator, then denominator.
    Rational,
    /// 8-bit signed integer.
    SignedByte,
    /// Raw bytes whose meaning depends on the tag.
    Undefined,
    /// 16-bit signed integer.
    SignedShort,
    /// 32-bit signed integer.
    SignedLong,
    /// Two `SignedLong`s: numerator, then denominator.
    SignedRational,
    /// 32-bit IEEE float.
    Float,
    /// 64-bit IEEE float.
    Double,
    /// 32-bit offset of a sub-IFD.
    Ifd,
}

impl FieldType {
    /// Parses a type code.
    ///
    /// Returns `None` for unknown codes. The TIFF spec tells readers to skip such entries.
    pub(crate) fn from_code(code: u16) -> Option<Self> {
        let field_type = match code {
            1 => Self::Byte,
            2 => Self::Ascii,
            3 => Self::Short,
            4 => Self::Long,
            5 => Self::Rational,
            6 => Self::SignedByte,
            7 => Self::Undefined,
            8 => Self::SignedShort,
            9 => Self::SignedLong,
            10 => Self::SignedRational,
            11 => Self::Float,
            12 => Self::Double,
            13 => Self::Ifd,
            _ => return None,
        };
        Some(field_type)
    }

    /// Size of one value of this type, in bytes.
    pub(crate) fn size_in_bytes(self) -> u64 {
        match self {
            Self::Byte | Self::Ascii | Self::SignedByte | Self::Undefined => 1,
            Self::Short | Self::SignedShort => 2,
            Self::Long | Self::SignedLong | Self::Float | Self::Ifd => 4,
            Self::Rational | Self::SignedRational | Self::Double => 8,
        }
    }
}
