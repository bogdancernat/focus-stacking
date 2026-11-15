//! Where an IFD starts, and how its numbers and offsets are encoded.

use super::byte_order::ByteOrder;

/// How the numbers and offsets inside one IFD are encoded.
///
/// Offsets in the main TIFF structure count from the start of the file.
/// Offsets inside an Olympus maker note count from the start of the maker
/// note, which also names its own byte order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct IfdLayout {
    /// Byte order of every number in the IFD and in its values.
    pub(crate) byte_order: ByteOrder,
    /// File position that the offsets stored in the IFD count from.
    pub(crate) offset_base: u64,
}

impl IfdLayout {
    /// Converts an offset stored in the IFD to a file position.
    pub(crate) fn position_of(self, offset: u32) -> u64 {
        // Saturating, so a corrupt offset fails the bounds check instead of overflowing.
        self.offset_base.saturating_add(u64::from(offset))
    }
}

/// Where an IFD starts, and how to read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct IfdLocation {
    /// File position of the IFD's entry count.
    pub(crate) position: u64,
    /// Encoding of the IFD's numbers and offsets.
    pub(crate) layout: IfdLayout,
}
