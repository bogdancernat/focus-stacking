//! Where a folder's stacks went in the list when some were deleted, or the folder was scanned again.

use std::collections::HashMap;

use stack_core::CacheKey;

use crate::selected_entries::SelectedEntries;

/// The new index of each stack that is still there with the same files.
///
/// A stack that gained, lost or changed a frame counts as gone: its result, and any
/// run stacking it, belong to other files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackMoves(HashMap<usize, usize>);

impl StackMoves {
    /// Matches the stacks with keys `earlier` to those with keys `now`, both in list order.
    pub fn between(earlier: &[Option<CacheKey>], now: &[Option<CacheKey>]) -> Self {
        let new_places: HashMap<CacheKey, usize> = now
            .iter()
            .enumerate()
            .filter_map(|(index, key)| Some(((*key)?, index)))
            .collect();
        let moves = earlier
            .iter()
            .enumerate()
            .filter_map(|(index, key)| Some((index, *new_places.get(key.as_ref()?)?)));
        Self(moves.collect())
    }

    /// Where the `count` stacks of a folder go when those at `removed` are deleted.
    pub fn after_removal(count: usize, removed: &SelectedEntries) -> Self {
        let kept = (0..count).filter(|&index| !removed.contains(index));
        Self(
            kept.map(|index| (index, removed.place_left_by(index)))
                .collect(),
        )
    }

    /// The `count` stacks of a folder stay where they are, but the one at `changed` lost
    /// some of its frames.
    pub fn after_change(count: usize, changed: usize) -> Self {
        let unchanged = (0..count).filter(|&index| index != changed);
        Self(unchanged.map(|index| (index, index)).collect())
    }

    /// The index now of the stack that was at `earlier`, or `None` if it is gone.
    pub fn new_index(&self, earlier: usize) -> Option<usize> {
        self.0.get(&earlier).copied()
    }

    /// Whether the stack now at `index` was there before the rescan.
    pub fn was_known(&self, index: usize) -> bool {
        self.0.values().any(|&now| now == index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(texts: &[&str]) -> Vec<Option<CacheKey>> {
        texts.iter().map(|text| text.parse().ok()).collect()
    }

    #[test]
    fn moves_stacks_up_past_deleted_ones() {
        let removed = [1, 3].into_iter().collect();
        let moves = StackMoves::after_removal(5, &removed);

        let new_indices: Vec<_> = (0..5).map(|index| moves.new_index(index)).collect();
        assert_eq!(new_indices, [Some(0), None, Some(1), None, Some(2)]);
    }

    #[test]
    fn follows_unchanged_stacks_and_drops_the_others() {
        // "-" doesn't parse, so it stands for a stack whose files can't be read.
        let moves = StackMoves::between(&keys(&["a", "b", "-", "c"]), &keys(&["d", "a", "-", "b"]));

        let new_indices: Vec<_> = (0..4).map(|index| moves.new_index(index)).collect();
        assert_eq!(new_indices, [Some(1), Some(3), None, None]);

        let known: Vec<_> = (0..4).map(|index| moves.was_known(index)).collect();
        assert_eq!(known, [false, true, false, true]);
    }
}
