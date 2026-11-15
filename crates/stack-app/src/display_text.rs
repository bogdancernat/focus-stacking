//! Short, human-readable text for file paths and errors, shared by the UI and the logs.

use std::borrow::Cow;
use std::error::Error;
use std::path::Path;

/// The last component of `path`, or the whole path for a root such as `/`.
pub fn display_name(path: &Path) -> Cow<'_, str> {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
}

/// An error followed by all its causes, on one line.
pub fn error_message(error: &(dyn Error + 'static)) -> String {
    let messages: Vec<String> = anyhow::Chain::new(error).map(ToString::to_string).collect();
    messages.join(": ")
}
