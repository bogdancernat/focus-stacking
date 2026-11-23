//! Showing exported files in the Finder, through macOS's `open` command.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context as _, bail};

/// macOS's command that opens files and folders as the Finder does.
const OPEN_COMMAND: &str = "open";

/// `open`'s option to select a file in a Finder window instead of opening it.
const SELECT_OPTION: &str = "-R";

/// Something to show in the Finder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FinderItem {
    /// A file, selected in a window of its folder.
    File(PathBuf),
    /// A folder, opened in a window.
    Folder(PathBuf),
}

impl FinderItem {
    /// What to show for files saved together: the file itself when there is one, or
    /// else the folder of the first, which holds them all. `None` without files.
    pub fn of_saved(paths: &[&Path]) -> Option<Self> {
        match paths {
            [] => None,
            [path] => Some(Self::File(path.to_path_buf())),
            [first, ..] => first.parent().map(|folder| Self::Folder(folder.to_owned())),
        }
    }

    /// Shows the item in the Finder. Waits for `open` to hand it over, which is quick.
    ///
    /// # Errors
    ///
    /// Returns an error if `open` can't run or fails, e.g. when the file is gone.
    pub fn show(&self) -> anyhow::Result<()> {
        let mut command = Command::new(OPEN_COMMAND);
        let path = match self {
            Self::File(path) => {
                command.arg(SELECT_OPTION).arg(path);
                path
            }
            Self::Folder(path) => {
                command.arg(path);
                path
            }
        };
        let status = command
            .status()
            .with_context(|| format!("cannot run `{OPEN_COMMAND}`"))?;
        if !status.success() {
            bail!("the Finder cannot show {}", path.display());
        }
        tracing::info!("Showed {} in the Finder", path.display());
        Ok(())
    }
}
