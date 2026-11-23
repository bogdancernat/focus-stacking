//! The stacks selected in the library: one by default, more with Cmd- and Shift-clicks.

use std::collections::BTreeSet;

use crate::selection::index_after_removal;

/// How a click on a stack's row changes which stacks are selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackClick {
    /// A plain click: select only this stack.
    Only,
    /// <kbd>Cmd</kbd>-click: add this stack to the selection, or take it out.
    Toggle,
    /// <kbd>Shift</kbd>-click: select every stack from the shown one to this one.
    Range,
}

/// The stacks selected in the library, by index. When there are several, the
/// inspector's Stack and Export act on all of them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectedStacks(BTreeSet<usize>);

impl SelectedStacks {
    /// Just the stack at `stack`.
    pub fn only(stack: usize) -> Self {
        Self(BTreeSet::from([stack]))
    }

    /// Every stack from `from` to `to`, both included, in either order.
    pub fn range(from: usize, to: usize) -> Self {
        Self((from.min(to)..=from.max(to)).collect())
    }

    /// Whether the stack at `stack` is selected.
    pub fn contains(&self, stack: usize) -> bool {
        self.0.contains(&stack)
    }

    /// How many stacks are selected.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether more than one stack is selected, so actions act on them all.
    pub fn is_several(&self) -> bool {
        self.0.len() > 1
    }

    /// The selected stacks, in library order.
    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().copied()
    }

    /// Adds the stack at `stack`.
    pub fn insert(&mut self, stack: usize) {
        self.0.insert(stack);
    }

    /// Takes out the stack at `stack`.
    pub fn remove(&mut self, stack: usize) {
        self.0.remove(&stack);
    }

    /// The selected stack nearest to `stack`, looking down the list first.
    pub fn nearest(&self, stack: usize) -> Option<usize> {
        let below = self.0.range(stack..).next();
        below.or_else(|| self.0.range(..stack).next_back()).copied()
    }

    /// This selection once the stack at `removed` is gone: stacks after it move up by one.
    pub fn after_stack_removed(&self, removed: usize) -> Self {
        let kept = self
            .iter()
            .filter_map(|stack| index_after_removal(stack, removed));
        Self(kept.collect())
    }
}

impl FromIterator<usize> for SelectedStacks {
    /// The stacks at the given indices.
    fn from_iter<I: IntoIterator<Item = usize>>(stacks: I) -> Self {
        Self(stacks.into_iter().collect())
    }
}
