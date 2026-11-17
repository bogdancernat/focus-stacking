//! Whether a stack's result still matches what stacking it now would make.

use stack_core::StackSettings;

/// What a stack is, or was, stacked with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StackInputs<'a> {
    pub settings: &'a StackSettings,
    /// The frames stacked, by index into the stack's frames, in shot order.
    pub frames: &'a [usize],
}

/// Whether a result matches the current settings and frames, and if not, what changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    UpToDate,
    SettingsChanged,
    FramesChanged,
    SettingsAndFramesChanged,
}

impl Freshness {
    /// Compares what a result was `stacked_with` to what stacking would use `now`.
    pub fn of(stacked_with: StackInputs<'_>, now: StackInputs<'_>) -> Self {
        let same_settings = stacked_with.settings == now.settings;
        let same_frames = stacked_with.frames == now.frames;
        match (same_settings, same_frames) {
            (true, true) => Self::UpToDate,
            (false, true) => Self::SettingsChanged,
            (true, false) => Self::FramesChanged,
            (false, false) => Self::SettingsAndFramesChanged,
        }
    }

    /// What changed since the result was stacked, or `None` when it is up to date.
    pub fn change(self) -> Option<&'static str> {
        match self {
            Self::UpToDate => None,
            Self::SettingsChanged => Some("settings changed"),
            Self::FramesChanged => Some("frames changed"),
            Self::SettingsAndFramesChanged => Some("settings and frames changed"),
        }
    }
}

#[cfg(test)]
mod tests {
    use stack_core::Alignment;

    use super::*;

    fn inputs<'a>(settings: &'a StackSettings, frames: &'a [usize]) -> StackInputs<'a> {
        StackInputs { settings, frames }
    }

    #[test]
    fn a_result_is_out_of_date_when_settings_or_frames_change() {
        let settings = StackSettings::default();
        let other = StackSettings {
            alignment: Alignment::Off,
            ..StackSettings::default()
        };
        assert_ne!(settings, other, "the test needs settings that differ");
        let frames = [0, 1, 2];
        let fewer = [0, 2];

        let compare = |now| Freshness::of(inputs(&settings, &frames), now);
        assert_eq!(compare(inputs(&settings, &frames)), Freshness::UpToDate);
        assert_eq!(compare(inputs(&other, &frames)), Freshness::SettingsChanged);
        assert_eq!(compare(inputs(&settings, &fewer)), Freshness::FramesChanged);
        assert_eq!(
            compare(inputs(&other, &fewer)),
            Freshness::SettingsAndFramesChanged
        );
        assert_eq!(Freshness::UpToDate.change(), None);
    }
}
