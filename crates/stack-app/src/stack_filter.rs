//! Which stacks the library shows: all of them, or only those waiting for one step.

use crate::ui::result_badge::ResultBadge;

/// Which stacks the library shows, by what they still need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StackFilter {
    #[default]
    All,
    /// Stacks without a result, to stack.
    NotStacked,
    /// Stacks whose result was made with other settings or frames, to restack.
    OutOfDate,
    /// Stacks whose up-to-date result is in no file yet, to export.
    NotExported,
}

impl StackFilter {
    /// Every filter, in the order the library offers them.
    pub const ALL: [Self; 4] = [
        Self::All,
        Self::NotStacked,
        Self::OutOfDate,
        Self::NotExported,
    ];

    /// The filter's name in the library.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::NotStacked => "Not stacked",
            Self::OutOfDate => "Out of date",
            Self::NotExported => "Not exported",
        }
    }

    /// What the filter shows, for its tooltip.
    pub fn hint(self) -> &'static str {
        match self {
            Self::All => "Show every stack.",
            Self::NotStacked => "Show only the stacks without a result.",
            Self::OutOfDate => {
                "Show only the stacks whose result was made with other settings or frames."
            }
            Self::NotExported => "Show only the stacks whose result is only in the app's cache.",
        }
    }

    /// What the library says when the filter keeps no stack.
    pub fn empty_text(self) -> &'static str {
        match self {
            Self::All => "No focus-bracketed frames in this folder.",
            Self::NotStacked => "Every stack is stacked.",
            Self::OutOfDate => "No result is out of date.",
            Self::NotExported => "Every up-to-date result is exported.",
        }
    }

    /// Whether the filter keeps a stack with result badge `badge`: `None` for a stack
    /// without a result.
    pub fn keeps(self, badge: Option<ResultBadge>) -> bool {
        match self {
            Self::All => true,
            Self::NotStacked => badge.is_none(),
            Self::OutOfDate => badge == Some(ResultBadge::OutOfDate),
            Self::NotExported => badge == Some(ResultBadge::Cached),
        }
    }

    /// The stacks the filter keeps, by index, of those with `badges`, by index.
    pub fn kept(self, badges: &[Option<ResultBadge>]) -> Vec<usize> {
        (0..badges.len())
            .filter(|&stack| self.keeps(badges[stack]))
            .collect()
    }

    /// How many of the stacks with `badges` the filter keeps.
    pub fn count(self, badges: &[Option<ResultBadge>]) -> usize {
        badges.iter().filter(|&&badge| self.keeps(badge)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One stack of each state: not stacked, stacked, exported, out of date, then
    /// another not stacked.
    const BADGES: [Option<ResultBadge>; 5] = [
        None,
        Some(ResultBadge::Cached),
        Some(ResultBadge::Exported),
        Some(ResultBadge::OutOfDate),
        None,
    ];

    #[test]
    fn each_filter_keeps_the_stacks_waiting_for_its_step() {
        let kept = StackFilter::ALL.map(|filter| filter.kept(&BADGES));
        let expected = [vec![0, 1, 2, 3, 4], vec![0, 4], vec![3], vec![1]];
        assert_eq!(kept, expected);
    }

    #[test]
    fn counts_match_what_is_kept() {
        for filter in StackFilter::ALL {
            assert_eq!(
                filter.count(&BADGES),
                filter.kept(&BADGES).len(),
                "{filter:?}"
            );
        }
    }

    #[test]
    fn no_stacks_keeps_none() {
        assert!(StackFilter::All.kept(&[]).is_empty());
    }
}
