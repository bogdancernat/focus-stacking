//! When a frame was taken, as the camera clock recorded it.

use std::fmt;

/// The time a frame was taken, to the second, in the camera's local time.
///
/// The fields run from year to second, so the derived `Ord` is chronological.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct CaptureTime {
    /// The year, such as 2026.
    pub year: u16,
    /// The month, 1 to 12.
    pub month: u8,
    /// The day of the month, 1 to 31.
    pub day: u8,
    /// The hour, 0 to 23.
    pub hour: u8,
    /// The minute, 0 to 59.
    pub minute: u8,
    /// The second, 0 to 59.
    pub second: u8,
}

impl fmt::Display for CaptureTime {
    /// Formats as `2026-11-15 09:41:07`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
        } = self;
        write!(
            f,
            "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}"
        )
    }
}

impl CaptureTime {
    /// Parses an Exif date and time, `YYYY:MM:DD HH:MM:SS`.
    ///
    /// Returns `None` for any other text, including the blank or all-zero
    /// values cameras write when their clock was never set.
    pub(crate) fn parse_exif(text: &str) -> Option<Self> {
        let (date, time) = text.trim().split_once(' ')?;
        let [year, month, day] = parse_colon_separated(date)?;
        let [hour, minute, second] = parse_colon_separated(time)?;
        let capture_time = Self {
            year,
            month: u8::try_from(month).ok()?,
            day: u8::try_from(day).ok()?,
            hour: u8::try_from(hour).ok()?,
            minute: u8::try_from(minute).ok()?,
            second: u8::try_from(second).ok()?,
        };
        capture_time.is_valid().then_some(capture_time)
    }

    /// Formats as an Exif date and time, `YYYY:MM:DD HH:MM:SS`, the format
    /// [`Self::parse_exif`] reads.
    pub(crate) fn to_exif(self) -> String {
        let Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
        } = self;
        format!("{year:04}:{month:02}:{day:02} {hour:02}:{minute:02}:{second:02}")
    }

    fn is_valid(&self) -> bool {
        (1..=12).contains(&self.month)
            && (1..=31).contains(&self.day)
            && self.hour < 24
            && self.minute < 60
            && self.second < 60
    }
}

/// Parses exactly three colon-separated numbers, such as `2026:11:15`.
fn parse_colon_separated(text: &str) -> Option<[u16; 3]> {
    let mut parts = text.split(':').map(|part| part.parse::<u16>().ok());
    let numbers = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(numbers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_exif_date_and_time() {
        let parsed = CaptureTime::parse_exif("2026:11:15 09:41:07");
        let expected = CaptureTime {
            year: 2026,
            month: 11,
            day: 15,
            hour: 9,
            minute: 41,
            second: 7,
        };
        assert_eq!(parsed, Some(expected));
        assert_eq!(expected.to_exif(), "2026:11:15 09:41:07");
    }

    #[test]
    fn rejects_unset_clocks_and_malformed_text() {
        let rejected = [
            "    :  :     :  :  ",
            "0000:00:00 00:00:00",
            "2026:13:15 09:41:07",
            "2026:11:15 24:00:00",
            "2026:11:15",
            "2026:11:15:01 09:41:07",
            "",
        ];
        for text in rejected {
            assert_eq!(CaptureTime::parse_exif(text), None, "text {text:?}");
        }
    }
}
