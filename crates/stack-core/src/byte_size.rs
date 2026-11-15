//! A number of bytes that displays in the largest fitting unit, such as `4.0 GB`.

use std::fmt;

/// Bytes per kilobyte, and the step between units. Memory sizes use binary
/// units, as macOS's Activity Monitor does.
const UNIT_STEP: f64 = 1024.0;

/// Unit names from bytes up, each [`UNIT_STEP`] times the previous.
const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// A size in bytes, such as a buffer limit.
///
/// Displays in the largest unit that keeps the value at 1 or more, with one
/// decimal: `512 B`, `320.0 MB`, `4.0 GB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ByteSize(pub u64);

impl fmt::Display for ByteSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut value = self.0 as f64;
        let mut unit = 0;
        while value >= UNIT_STEP && unit + 1 < UNITS.len() {
            value /= UNIT_STEP;
            unit += 1;
        }
        if unit == 0 {
            write!(f, "{} B", self.0)
        } else {
            write!(f, "{value:.1} {}", UNITS[unit])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_largest_fitting_unit() {
        let shown = |bytes| ByteSize(bytes).to_string();
        assert_eq!(shown(0), "0 B");
        assert_eq!(shown(1023), "1023 B");
        assert_eq!(shown(1024), "1.0 KB");
        assert_eq!(shown(320 * 1024 * 1024), "320.0 MB");
        assert_eq!(shown(u64::from(u32::MAX)), "4.0 GB");
        assert_eq!(shown(u64::MAX), "16777216.0 TB");
    }
}
