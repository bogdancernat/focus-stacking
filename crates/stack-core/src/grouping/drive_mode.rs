//! The Olympus drive mode: single shot, focus bracketing, or something else.

/// First `DriveMode` value of a single shot (ExifTool's Olympus tags; confirmed on E-M1 III files).
const SINGLE_SHOT_MODE: u16 = 0;

/// First `DriveMode` value of any bracketing sequence (ExifTool's Olympus tags).
const BRACKETING_MODE: u16 = 5;

/// Bit of the third `DriveMode` value that marks focus bracketing, as opposed
/// to exposure or white-balance bracketing (ExifTool's Olympus tags; confirmed
/// on E-M1 III files).
const FOCUS_BRACKETING_FLAG: u16 = 1 << 6;

/// Position of a frame within a focus-bracketing sequence, counting from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ShotNumber(pub u16);

/// How the camera was shooting when it took a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DriveMode {
    /// One frame per shutter press.
    Single,
    /// One frame of an in-camera focus-bracketing sequence.
    FocusBracket {
        /// The frame's position in the sequence.
        shot: ShotNumber,
    },
    /// Any other mode, such as continuous shooting or exposure bracketing.
    Other,
}

impl DriveMode {
    /// Parses the values of the Olympus `DriveMode` tag (`0x0600`).
    ///
    /// The E-M1 III writes six values, e.g. `[0, 0, 0, 0, 0, 1]` for a single
    /// shot and `[5, 3, 64, 0, 4, 35]` for shot 3 of a focus bracket.
    pub(crate) fn from_values(values: &[u16]) -> Self {
        match *values {
            [SINGLE_SHOT_MODE, ..] => Self::Single,
            [BRACKETING_MODE, shot, flags, ..] if is_focus_bracket(shot, flags) => {
                Self::FocusBracket {
                    shot: ShotNumber(shot),
                }
            }
            _ => Self::Other,
        }
    }
}

/// Whether bracketing values describe focus bracketing. Shot numbers start at 1.
fn is_focus_bracket(shot: u16, flags: u16) -> bool {
    flags & FOCUS_BRACKETING_FLAG != 0 && shot > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_shots_and_focus_brackets() {
        assert_eq!(
            DriveMode::from_values(&[0, 0, 0, 0, 0, 1]),
            DriveMode::Single
        );
        assert_eq!(
            DriveMode::from_values(&[5, 3, 64, 0, 4, 35]),
            DriveMode::FocusBracket {
                shot: ShotNumber(3)
            }
        );
    }

    #[test]
    fn other_bracketing_and_malformed_values_are_other() {
        let exposure_bracket = [5, 2, 1, 0, 0, 0];
        let shot_zero = [5, 0, 64, 0, 4, 35];
        let continuous = [1, 0, 0, 0, 0, 0];
        let too_short = [5, 3];
        for values in [
            &exposure_bracket[..],
            &shot_zero,
            &continuous,
            &too_short,
            &[],
        ] {
            assert_eq!(
                DriveMode::from_values(values),
                DriveMode::Other,
                "values {values:?}"
            );
        }
    }
}
