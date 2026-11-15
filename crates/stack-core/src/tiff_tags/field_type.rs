//! The data types a TIFF entry can hold.

/// Data type of the values in an IFD entry.
///
/// Codes 1 to 12 come from the TIFF 6.0 spec, section 2. Code 13 (`IFD`) comes
/// from Adobe's TIFF Technical Note 1; Olympus uses it for maker-note sub-IFDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum FieldType {
    Byte,
    Ascii,
    Short,
    Long,
    Rational,
    SignedByte,
    Undefined,
    SignedShort,
    SignedLong,
    SignedRational,
    Float,
    Double,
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
