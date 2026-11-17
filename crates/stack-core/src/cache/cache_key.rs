//! The key a stack's result is cached under, taken from its frames' files.

use std::fmt;
use std::fs;
use std::num::ParseIntError;
use std::str::FromStr;
use std::time::UNIX_EPOCH;

use super::cache_error::CacheError;
use crate::grouping::FocusStack;

/// FNV-1a's 64-bit offset basis, from the FNV specification (Fowler, Noll, Vo).
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

/// FNV-1a's 64-bit prime, from the same specification.
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Identifies a stack's frames on disk by their file names, sizes and modification times.
///
/// Changing, adding or removing a frame changes the key, so a cached result never
/// stands in for different files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CacheKey(u64);

impl CacheKey {
    /// The key of `stack`'s frames, as they are on disk now.
    ///
    /// # Errors
    ///
    /// Returns [`CacheError::FrameMetadata`] if a frame's file details can't be read.
    pub fn of_stack(stack: &FocusStack) -> Result<Self, CacheError> {
        let mut hash = Fnv1a::new();
        for frame in &stack.frames {
            let metadata = fs::metadata(&frame.path).map_err(|source| {
                let path = frame.path.clone();
                CacheError::FrameMetadata { path, source }
            })?;
            // Without a usable modification time, name and size still tell files apart.
            let modified = metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .unwrap_or_default();
            let name = frame
                .path
                .file_name()
                .unwrap_or_default()
                .as_encoded_bytes();
            // The length first, so names that run into the next field can't collide.
            hash.write(&name.len().to_le_bytes());
            hash.write(name);
            hash.write(&metadata.len().to_le_bytes());
            hash.write(&modified.as_nanos().to_le_bytes());
        }
        Ok(Self(hash.value()))
    }
}

/// Shows the key as 16 hex digits, as used in cache file names.
impl fmt::Display for CacheKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

/// Reads a key back from the 16 hex digits [`Display`](fmt::Display) shows it as,
/// e.g. to look up something stored under it.
impl FromStr for CacheKey {
    type Err = ParseIntError;

    /// # Errors
    ///
    /// Returns an error if `text` is not a hexadecimal number that fits in 64 bits.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        u64::from_str_radix(text, 16).map(Self)
    }
}

/// The FNV-1a hash. Unlike std's hasher, its output never changes between Rust
/// releases, which would orphan every cached result.
struct Fnv1a(u64);

impl Fnv1a {
    fn new() -> Self {
        Self(FNV_OFFSET_BASIS)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
        }
    }

    fn value(&self) -> u64 {
        self.0
    }
}
