//! Short, human-readable text for file paths, errors, capture times and exposure,
//! shared by the UI and the logs.

use std::borrow::Cow;
use std::error::Error;
use std::path::Path;
use std::time::Duration;

use stack_core::CaptureTime;

/// Exposure times within this fraction of `1/N` seconds are shown as `1/N`.
/// Cameras store fast shutter speeds as exact fractions, so a small margin is enough.
const RECIPROCAL_TOLERANCE: f64 = 0.05;

/// Month abbreviations, January first, for dates that read the same in every locale.
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The last component of `path`, or the whole path for a root such as `/`.
pub fn display_name(path: &Path) -> Cow<'_, str> {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
}

/// An error followed by all its causes, on one line.
pub fn error_message(error: &(dyn Error + 'static)) -> String {
    let messages: Vec<String> = anyhow::Chain::new(error).map(ToString::to_string).collect();
    messages.join(": ")
}

/// Formats a shutter speed the way cameras show it: `1/250 s`, or `0.6 s` and `2.0 s`.
pub fn format_exposure(exposure: Duration) -> String {
    let seconds = exposure.as_secs_f64();
    let reciprocal = (1.0 / seconds).round();
    let is_fraction = (seconds * reciprocal - 1.0).abs() < RECIPROCAL_TOLERANCE;
    if seconds < 1.0 && is_fraction {
        format!("1/{reciprocal} s")
    } else {
        format!("{seconds:.1} s")
    }
}

/// Formats a capture time as `15 Nov 2026, 09:41`.
/// Falls back to the full `2026-11-15 09:41:07` for a month outside 1 to 12.
pub fn format_capture_time(time: CaptureTime) -> String {
    let month_index = usize::from(time.month).wrapping_sub(1);
    let Some(month) = MONTHS.get(month_index) else {
        return time.to_string();
    };
    format!(
        "{} {month} {}, {:02}:{:02}",
        time.day, time.year, time.hour, time.minute
    )
}
