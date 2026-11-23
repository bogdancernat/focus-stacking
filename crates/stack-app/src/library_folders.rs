//! The folders in the user's library, remembered between runs, sorted by name.
//!
//! A folder stays in the library until the user removes it, even while it can't be
//! found, e.g. on a card that is out of the reader: it comes back when the card does.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use crate::display_text::display_name;

/// Whether a library folder was there when last looked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    Found,
    /// Gone, e.g. moved, deleted, or on a card that was ejected.
    Missing,
}

/// One folder in the library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryFolder {
    pub path: PathBuf,
    pub presence: Presence,
}

/// The library's folders, sorted by name, each once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryFolders(Vec<LibraryFolder>);

impl LibraryFolders {
    /// Reads folders back from [`Self::to_text`]'s output, taking them as found until
    /// [`Self::look_for_all`] checks.
    pub fn from_text(text: &str) -> Self {
        let mut folders = Self::default();
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            folders.add(PathBuf::from(line));
        }
        folders
    }

    /// The folders as text, one path per line, for the app's storage. A path that
    /// isn't valid UTF-8 comes back altered, and then reads as missing.
    pub fn to_text(&self) -> String {
        let lines: Vec<String> = self
            .0
            .iter()
            .map(|folder| folder.path.to_string_lossy().into_owned())
            .collect();
        lines.join("\n")
    }

    /// Adds the folder at `path`, as found, unless it is in the library already.
    pub fn add(&mut self, path: PathBuf) {
        if self.contains(&path) {
            self.mark(&path, Presence::Found);
            return;
        }
        let folder = LibraryFolder {
            path,
            presence: Presence::Found,
        };
        let index = self
            .0
            .partition_point(|other| by_name(&other.path, &folder.path) == Ordering::Less);
        self.0.insert(index, folder);
    }

    /// Takes the folder at `path` out of the library. Its files stay where they are.
    pub fn remove(&mut self, path: &Path) {
        self.0.retain(|folder| folder.path != path);
    }

    /// The folder at `path`, if it is in the library.
    pub fn get(&self, path: &Path) -> Option<&LibraryFolder> {
        self.0.iter().find(|folder| folder.path == path)
    }

    /// Whether the folder at `path` is in the library.
    pub fn contains(&self, path: &Path) -> bool {
        self.0.iter().any(|folder| folder.path == path)
    }

    /// Records whether the folder at `path` was there when last looked for.
    pub fn mark(&mut self, path: &Path, presence: Presence) {
        if let Some(folder) = self.0.iter_mut().find(|folder| folder.path == path) {
            folder.presence = presence;
        }
    }

    /// Looks on disk for every folder, and records which are there.
    pub fn look_for_all(&mut self) {
        for folder in &mut self.0 {
            folder.presence = if folder.path.is_dir() {
                Presence::Found
            } else {
                Presence::Missing
            };
        }
    }

    /// The folders, sorted by name.
    pub fn iter(&self) -> impl Iterator<Item = &LibraryFolder> {
        self.0.iter()
    }

    /// How many folders the library holds.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the library holds no folder at all.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Orders folders by name, ignoring case, then by where they are, so two folders of
/// the same name, such as two cards' `100OLYMP`, keep a fixed order.
fn by_name(a: &Path, b: &Path) -> Ordering {
    let name = |path| display_name(path).to_lowercase();
    name(a).cmp(&name(b)).then_with(|| a.cmp(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(folders: &LibraryFolders) -> Vec<&str> {
        folders
            .iter()
            .filter_map(|folder| folder.path.to_str())
            .collect()
    }

    #[test]
    fn add_sorts_by_name_and_skips_duplicates() {
        let mut folders = LibraryFolders::default();
        folders.add(PathBuf::from("/b/macro"));
        folders.add(PathBuf::from("/a/Bees"));
        folders.add(PathBuf::from("/c/100OLYMP"));
        folders.add(PathBuf::from("/a/100OLYMP"));
        folders.add(PathBuf::from("/b/macro"));
        let expected = ["/a/100OLYMP", "/c/100OLYMP", "/a/Bees", "/b/macro"];
        assert_eq!(paths(&folders), expected);
    }

    #[test]
    fn text_round_trips_and_skips_blank_lines() {
        let folders = LibraryFolders::from_text("/b/macro\n\n/a/Bees\n");
        assert_eq!(folders.to_text(), "/a/Bees\n/b/macro");
        assert_eq!(LibraryFolders::from_text(&folders.to_text()), folders);
    }

    #[test]
    fn remove_and_mark() {
        let mut folders = LibraryFolders::from_text("/a\n/b");
        folders.mark(Path::new("/b"), Presence::Missing);
        folders.remove(Path::new("/a"));
        let only = folders.iter().next().map(|folder| folder.presence);
        assert_eq!((folders.len(), only), (1, Some(Presence::Missing)));
    }
}
