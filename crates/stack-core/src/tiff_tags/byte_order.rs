//! Byte order of the numbers in a TIFF file.

/// Byte order mark of little-endian ("Intel") data, from the TIFF 6.0 spec, section 2.
const LITTLE_ENDIAN_MARK: [u8; 2] = *b"II";

/// Byte order mark of big-endian ("Motorola") data, from the TIFF 6.0 spec, section 2.
const BIG_ENDIAN_MARK: [u8; 2] = *b"MM";

/// Byte order of the multi-byte numbers in a TIFF file or maker note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ByteOrder {
    /// Least significant byte first (`II`).
    LittleEndian,
    /// Most significant byte first (`MM`).
    BigEndian,
}

impl ByteOrder {
    /// Parses the two-byte mark that starts a TIFF header or an Olympus maker note.
    pub(crate) fn from_mark(mark: [u8; 2]) -> Option<Self> {
        match mark {
            LITTLE_ENDIAN_MARK => Some(Self::LittleEndian),
            BIG_ENDIAN_MARK => Some(Self::BigEndian),
            _ => None,
        }
    }

    /// Decodes a 16-bit unsigned integer.
    pub(crate) fn decode_u16(self, bytes: [u8; 2]) -> u16 {
        match self {
            Self::LittleEndian => u16::from_le_bytes(bytes),
            Self::BigEndian => u16::from_be_bytes(bytes),
        }
    }

    /// Decodes a 32-bit unsigned integer.
    pub(crate) fn decode_u32(self, bytes: [u8; 4]) -> u32 {
        match self {
            Self::LittleEndian => u32::from_le_bytes(bytes),
            Self::BigEndian => u32::from_be_bytes(bytes),
        }
    }
}
