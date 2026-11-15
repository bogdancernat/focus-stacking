//! An image file directory (IFD): the list of tagged entries in a TIFF directory.

use super::ifd_entry::{ENTRY_LEN, IfdEntry};
use super::ifd_location::IfdLayout;

/// The tagged entries of one TIFF or maker-note directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ifd {
    entries: Vec<IfdEntry>,
}

impl Ifd {
    /// Parses the raw entries of an IFD, without its leading entry count.
    ///
    /// Entries with unknown field types are skipped, and a trailing partial entry is ignored.
    pub(crate) fn parse(entry_bytes: &[u8], layout: IfdLayout) -> Self {
        let (raw_entries, _partial) = entry_bytes.as_chunks::<ENTRY_LEN>();
        let entries = raw_entries
            .iter()
            .filter_map(|&raw| IfdEntry::parse(raw, layout))
            .collect();
        Self { entries }
    }

    /// The entry with this tag, if the IFD has one.
    pub(crate) fn entry(&self, tag: u16) -> Option<&IfdEntry> {
        self.entries.iter().find(|entry| entry.tag == tag)
    }
}
