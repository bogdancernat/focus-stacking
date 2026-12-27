//! When a frame was taken, as the camera clock recorded it.

use std::fmt;
use std::time::Duration;

/// Years after which the pattern of leap years repeats.
const YEARS_PER_CYCLE: u64 = 400;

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

    /// The time from `earlier` to this one, or zero if it isn't earlier.
    pub(crate) fn since(self, earlier: Self) -> Duration {
        Duration::from_secs(self.seconds().saturating_sub(earlier.seconds()))
    }

    /// Seconds since a fixed day long before any photo.
    fn seconds(self) -> u64 {
        let hours = self.days() * 24 + u64::from(self.hour);
        let minutes = hours * 60 + u64::from(self.minute);
        minutes * 60 + u64::from(self.second)
    }

    /// Days since a fixed day long before any photo.
    ///
    /// Counts years from March, so the leap day comes last and the lengths of the
    /// months before any month follow one formula.
    fn days(self) -> u64 {
        let month = u64::from(self.month);
        let (years_back, months_since_march) = if month < 3 {
            (1, month + 9)
        } else {
            (0, month - 3)
        };
        // A whole cycle more, so that year 0 can't go below zero.
        let year = u64::from(self.year) + YEARS_PER_CYCLE - years_back;
        let leap_days = year / 4 - year / 100 + year / 400;
        // 153 days in every five months from March on.
        let days_before_month = (153 * months_since_march + 2) / 5;
        year * 365 + leap_days + days_before_month + u64::from(self.day)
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
    fn measures_time_across_days_months_and_leap_years() {
        let seconds_between = |earlier: &str, later: &str| {
            let parse = |text| CaptureTime::parse_exif(text).expect("test times are valid");
            parse(later).since(parse(earlier)).as_secs()
        };
        let day = 24 * 60 * 60;
        let cases = [
            ("2026:11:15 09:41:07", "2026:11:15 09:42:10", 63),
            ("2026:12:31 23:59:59", "2027:01:01 00:00:01", 2),
            ("2026:02:28 12:00:00", "2026:03:01 12:00:00", day),
            ("2028:02:28 12:00:00", "2028:03:01 12:00:00", 2 * day),
            ("2026:04:30 12:00:00", "2026:05:01 12:00:00", day),
            ("2026:07:31 12:00:00", "2026:08:01 12:00:00", day),
            ("2026:01:01 00:00:00", "2027:01:01 00:00:00", 365 * day),
            ("2026:11:15 09:41:07", "2026:11:15 09:41:00", 0),
        ];
        for (earlier, later, expected) in cases {
            assert_eq!(
                seconds_between(earlier, later),
                expected,
                "{earlier} to {later}"
            );
        }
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
