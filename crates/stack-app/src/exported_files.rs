//! The file each stack was last exported to, remembered between runs.
//!
//! A stack is known by the key its result is cached under, as in `StackNames`, so
//! the record follows the stack's files when their folder is moved or renamed.

use std::collections::BTreeMap;
use std::path::PathBuf;

use stack_core::CacheKey;

/// Separates the fields of a stored line. Paths may hold one, so the path comes last
/// and keeps any that follow.
const SEPARATOR: char = '\t';

/// Stored text of [`ExportState::Current`].
const CURRENT_TEXT: &str = "current";

/// Stored text of [`ExportState::Stale`].
const STALE_TEXT: &str = "stale";

/// Whether an exported file still holds its stack's result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportState {
    /// The file holds the stack's current result.
    Current,
    /// The stack was restacked or its result removed since: the file holds an older one.
    Stale,
}

impl ExportState {
    fn to_text(self) -> &'static str {
        match self {
            Self::Current => CURRENT_TEXT,
            Self::Stale => STALE_TEXT,
        }
    }

    fn from_text(text: &str) -> Option<Self> {
        match text {
            CURRENT_TEXT => Some(Self::Current),
            STALE_TEXT => Some(Self::Stale),
            _ => None,
        }
    }
}

/// Where a stack's result was last exported to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportedFile {
    pub path: PathBuf,
    pub state: ExportState,
}

/// The stacks' exported files, by key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExportedFiles(BTreeMap<CacheKey, ExportedFile>);

impl ExportedFiles {
    /// Reads the record back from [`Self::to_text`]'s output. Lines that don't parse
    /// are skipped, so one bad line never loses the others.
    pub fn from_text(text: &str) -> Self {
        let files = text.lines().filter_map(|line| {
            let mut fields = line.splitn(3, SEPARATOR);
            let key = fields.next()?.parse().ok()?;
            let state = ExportState::from_text(fields.next()?)?;
            let path = fields.next().filter(|path| !path.is_empty())?;
            let file = ExportedFile {
                path: PathBuf::from(path),
                state,
            };
            Some((key, file))
        });
        Self(files.collect())
    }

    /// The record as text, one `key<TAB>state<TAB>path` line per stack, for the app's
    /// storage. A path with a line break in it is left out, as it couldn't be read back.
    pub fn to_text(&self) -> String {
        let lines: Vec<String> = self
            .0
            .iter()
            .filter_map(|(key, file)| {
                let path = file.path.to_string_lossy();
                let state = file.state.to_text();
                (!path.contains('\n')).then(|| format!("{key}{SEPARATOR}{state}{SEPARATOR}{path}"))
            })
            .collect();
        lines.join("\n")
    }

    /// The file the stack with `key` was last exported to, if any. It may have been
    /// moved or deleted since.
    pub fn get(&self, key: CacheKey) -> Option<&ExportedFile> {
        self.0.get(&key)
    }

    /// How many stacks have an exported file on record.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Records that the current result of the stack with `key` was saved at `path`.
    pub fn record(&mut self, key: CacheKey, path: PathBuf) {
        let state = ExportState::Current;
        self.0.insert(key, ExportedFile { path, state });
    }

    /// Records that the result of the stack with `key` changed, so its exported file,
    /// if any, now holds an older one. Returns that file's path.
    pub fn mark_stale(&mut self, key: CacheKey) -> Option<&PathBuf> {
        let file = self.0.get_mut(&key)?;
        file.state = ExportState::Stale;
        Some(&file.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str) -> CacheKey {
        text.parse().expect("test keys are hex")
    }

    fn state(files: &ExportedFiles, text: &str) -> Option<ExportState> {
        files.0.get(&key(text)).map(|file| file.state)
    }

    #[test]
    fn text_round_trips() {
        let mut files = ExportedFiles::default();
        files.record(key("1"), PathBuf::from("/Photos/Stacked/bee.tif"));
        files.record(key("2"), PathBuf::from("/Photos/odd\tname.tif"));
        files.mark_stale(key("2"));
        assert_eq!(ExportedFiles::from_text(&files.to_text()), files);
    }

    #[test]
    fn from_text_skips_bad_lines() {
        let text =
            "zz\tcurrent\t/a.tif\n1\tunknown\t/b.tif\n2\tcurrent\n3\tstale\t/c.tif\n4\tcurrent\t";
        let files = ExportedFiles::from_text(text);
        assert_eq!(files.len(), 1);
        assert_eq!(state(&files, "3"), Some(ExportState::Stale));
    }

    #[test]
    fn a_new_result_marks_the_export_stale_until_exported_again() {
        let mut files = ExportedFiles::default();
        let path = PathBuf::from("/Photos/Stacked/bee.tif");
        files.record(key("1"), path.clone());
        assert_eq!(state(&files, "1"), Some(ExportState::Current));
        assert_eq!(files.mark_stale(key("1")), Some(&path));
        assert_eq!(state(&files, "1"), Some(ExportState::Stale));
        files.record(key("1"), path);
        assert_eq!(state(&files, "1"), Some(ExportState::Current));
        assert_eq!(files.mark_stale(key("2")), None);
    }
}
