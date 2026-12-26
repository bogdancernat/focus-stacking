//! Where a folder's stacks went in the list when the folder was scanned again.

use std::collections::HashMap;

use stack_core::CacheKey;

/// The new index of each stack whose files stayed the same through a rescan.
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
    fn follows_unchanged_stacks_and_drops_the_others() {
        // "-" doesn't parse, so it stands for a stack whose files can't be read.
        let moves = StackMoves::between(&keys(&["a", "b", "-", "c"]), &keys(&["d", "a", "-", "b"]));

        let new_indices: Vec<_> = (0..4).map(|index| moves.new_index(index)).collect();
        assert_eq!(new_indices, [Some(1), Some(3), None, None]);

        let known: Vec<_> = (0..4).map(|index| moves.was_known(index)).collect();
        assert_eq!(known, [false, true, false, true]);
    }
}
