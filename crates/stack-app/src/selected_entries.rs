//! The entries selected in one list, such as the library's stacks or single images, or
//! the filmstrip's frames: one by default, more with Cmd- and Shift-clicks.

use std::collections::BTreeSet;

/// How a click on an entry changes which entries of its list are selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryClick {
    /// A plain click: select only this entry.
    Only,
    /// <kbd>Cmd</kbd>-click: add this entry to the selection, or take it out.
    Toggle,
    /// <kbd>Shift</kbd>-click: select every entry from the shown one to this one.
    Range,
}

/// The selected entries of one list, by index. When there are several, actions act on
/// all of them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectedEntries(BTreeSet<usize>);

impl SelectedEntries {
    /// Just the entry at `index`.
    pub fn only(index: usize) -> Self {
        Self(BTreeSet::from([index]))
    }

    /// Every entry from `from` to `to`, both included, in either order.
    pub fn range(from: usize, to: usize) -> Self {
        Self((from.min(to)..=from.max(to)).collect())
    }

    /// Whether the entry at `index` is selected.
    pub fn contains(&self, index: usize) -> bool {
        self.0.contains(&index)
    }

    /// How many entries are selected.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether more than one entry is selected, so actions act on them all.
    pub fn is_several(&self) -> bool {
        self.0.len() > 1
    }

    /// The selected entries, in list order.
    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().copied()
    }

    /// Adds the entry at `index`.
    pub fn insert(&mut self, index: usize) {
        self.0.insert(index);
    }

    /// Takes out the entry at `index`.
    pub fn remove(&mut self, index: usize) {
        self.0.remove(&index);
    }

    /// The selected entry nearest to `index`, looking down the list first.
    pub fn nearest(&self, index: usize) -> Option<usize> {
        let below = self.0.range(index..).next();
        below.or_else(|| self.0.range(..index).next_back()).copied()
    }

    /// What an action on the entry at `index` acts on: every selected entry if it is one
    /// of them, as in Finder, else only itself.
    pub fn targets_of(&self, index: usize) -> Self {
        if self.contains(index) {
            self.clone()
        } else {
            Self::only(index)
        }
    }

    /// This selection once the entries `removed` are gone and those after them moved up.
    pub fn without(&self, removed: &Self) -> Self {
        let kept = self.iter().filter(|&index| !removed.contains(index));
        kept.map(|index| removed.place_left_by(index)).collect()
    }

    /// Where the entry at `index` ends up once these entries are gone, or if it is one
    /// of them, the entry that takes its place.
    pub fn place_left_by(&self, index: usize) -> usize {
        index - self.0.range(..index).count()
    }
}

impl FromIterator<usize> for SelectedEntries {
    /// The entries at the given indices.
    fn from_iter<I: IntoIterator<Item = usize>>(entries: I) -> Self {
        Self(entries.into_iter().collect())
    }
}
