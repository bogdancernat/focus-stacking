//! What each library folder holds, counted when it was last shown and remembered
//! between runs, so folders can be told apart without opening them.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

/// How many stacks a folder has, and how many of them are stacked and exported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FolderSummary {
    pub stacks: usize,
    /// Stacks with a result.
    pub stacked: usize,
    /// Stacks whose result is saved in a file.
    pub exported: usize,
}

impl fmt::Display for FolderSummary {
    /// "12 stacks · 8 stacked · 3 exported", leaving out the counts of none.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.stacks {
            0 => return formatter.write_str("No stacks"),
            1 => formatter.write_str("1 stack")?,
            stacks => write!(formatter, "{stacks} stacks")?,
        }
        if self.stacked > 0 {
            write!(formatter, " · {} stacked", self.stacked)?;
        }
        if self.exported > 0 {
            write!(formatter, " · {} exported", self.exported)?;
        }
        Ok(())
    }
}

/// The summaries of the folders shown so far, by path.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FolderSummaries(BTreeMap<PathBuf, FolderSummary>);

impl FolderSummaries {
    /// Reads summaries back from [`Self::to_text`]'s output, skipping lines that don't
    /// parse.
    pub fn from_text(text: &str) -> Self {
        Self(text.lines().filter_map(parse_line).collect())
    }

    /// The summaries as text, for the app's storage: one folder per line, its counts
    /// and path separated by tabs. Paths that aren't valid UTF-8 or hold a line break
    /// are left out, and those folders show where they are until shown again.
    pub fn to_text(&self) -> String {
        let lines: Vec<String> = self
            .0
            .iter()
            .filter_map(|(path, summary)| {
                let path = path.to_str().filter(|path| !path.contains('\n'))?;
                let FolderSummary {
                    stacks,
                    stacked,
                    exported,
                } = summary;
                Some(format!("{stacks}\t{stacked}\t{exported}\t{path}"))
            })
            .collect();
        lines.join("\n")
    }

    /// The summary of the folder at `path`, if it was ever shown.
    pub fn get(&self, path: &Path) -> Option<FolderSummary> {
        self.0.get(path).copied()
    }

    /// Records `summary` as what the folder at `path` holds.
    pub fn record(&mut self, path: &Path, summary: FolderSummary) {
        // Called every frame: the path is copied only when the counts change.
        if self.get(path) != Some(summary) {
            self.0.insert(path.to_owned(), summary);
        }
    }

    /// Forgets the summary of the folder at `path`, e.g. once it leaves the library.
    pub fn remove(&mut self, path: &Path) {
        self.0.remove(path);
    }
}

/// Reads one line of [`FolderSummaries::to_text`]'s output.
fn parse_line(line: &str) -> Option<(PathBuf, FolderSummary)> {
    let mut fields = line.splitn(4, '\t');
    let mut count = || fields.next()?.parse().ok();
    let summary = FolderSummary {
        stacks: count()?,
        stacked: count()?,
        exported: count()?,
    };
    let path = fields.next().filter(|path| !path.is_empty())?;
    Some((PathBuf::from(path), summary))
}
