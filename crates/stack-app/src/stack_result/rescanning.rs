//! Keeping results with their stacks when the folder is scanned again.

use std::mem;

use super::StackResults;
use crate::stack_moves::StackMoves;

impl StackResults {
    /// Moves every result to its stack's new index, and drops those of stacks that are
    /// gone. What is shown or loading stays so, and only follows its stack.
    pub fn follow_moves(&mut self, moves: &StackMoves) {
        let kept = mem::take(&mut self.results)
            .into_iter()
            .filter_map(|mut result| {
                result.stack = moves.new_index(result.stack)?;
                Some(result)
            });
        self.results = kept.collect();
        self.shown = self.shown.take().and_then(|mut shown| {
            shown.stack = moves.new_index(shown.stack)?;
            Some(shown)
        });
        self.loading = self.loading.take().and_then(|mut load| {
            load.stack = moves.new_index(load.stack)?;
            Some(load)
        });
    }
}
