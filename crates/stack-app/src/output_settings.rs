//! Where exported TIFFs are saved, as the inspector's Output section sets it,
//! remembered between runs.

use std::path::{Path, PathBuf};

use crate::output_folder::DialogStart;

/// Stored text of [`SaveTo::StackedFolder`].
const STACKED_FOLDER_TEXT: &str = "stacked";

/// Stored text of [`SaveTo::Custom`].
const CUSTOM_TEXT: &str = "custom";

/// Stored text of [`SaveTo::Ask`].
const ASK_TEXT: &str = "ask";

/// Where Export saves TIFFs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SaveTo {
    /// The `Stacked` folder inside the folder of the stack's frames.
    #[default]
    StackedFolder,
    /// The folder the user chose, for every stack.
    Custom,
    /// A dialog asks each time.
    Ask,
}

/// The Output section's settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutputSettings {
    /// Never [`SaveTo::Custom`] without a `custom_folder`.
    pub save_to: SaveTo,
    /// The folder chosen for [`SaveTo::Custom`]. Kept while another choice is made,
    /// so going back to Custom needs no dialog.
    pub custom_folder: Option<PathBuf>,
}

impl OutputSettings {
    /// Reads the settings back from [`Self::to_text`]'s output: the choice on the
    /// first line, the custom folder on the second. Custom without a folder reads as
    /// the default, as does anything that doesn't parse.
    pub fn from_text(text: &str) -> Self {
        let mut lines = text.lines();
        let save_to = match lines.next() {
            Some(CUSTOM_TEXT) => SaveTo::Custom,
            Some(ASK_TEXT) => SaveTo::Ask,
            _ => SaveTo::StackedFolder,
        };
        let custom_folder = lines
            .next()
            .filter(|line| !line.is_empty())
            .map(PathBuf::from);
        let save_to = match (save_to, &custom_folder) {
            (SaveTo::Custom, None) => SaveTo::StackedFolder,
            (save_to, _) => save_to,
        };
        Self {
            save_to,
            custom_folder,
        }
    }

    /// The settings as text, for the app's storage. A folder whose path isn't valid
    /// UTF-8 comes back altered, and Export then reports it as missing.
    pub fn to_text(&self) -> String {
        let save_to = match self.save_to {
            SaveTo::StackedFolder => STACKED_FOLDER_TEXT,
            SaveTo::Custom => CUSTOM_TEXT,
            SaveTo::Ask => ASK_TEXT,
        };
        let folder = self
            .custom_folder
            .as_deref()
            .map(Path::to_string_lossy)
            .unwrap_or_default();
        format!("{save_to}\n{folder}")
    }

    /// Chooses `folder` for Custom, and Custom.
    pub fn choose_custom_folder(&mut self, folder: PathBuf) {
        self.custom_folder = Some(folder);
        self.save_to = SaveTo::Custom;
    }

    /// Where a save dialog for the stacks in `opened` starts.
    pub fn dialog_start<'a>(&'a self, opened: &'a Path) -> DialogStart<'a> {
        match (self.save_to, &self.custom_folder) {
            (SaveTo::Custom, Some(folder)) => DialogStart::Folder(folder),
            _ => DialogStart::StackedIn(opened),
        }
    }
}
