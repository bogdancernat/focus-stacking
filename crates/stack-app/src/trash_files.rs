//! Moving RAW files to the Trash once the user confirms, locked ones included.
//!
//! The Finder refuses to move any of the files when one of them is locked, as those
//! protected on the camera are. The user is told, and going on unlocks them.

use std::fs;
use std::os::macos::fs::MetadataExt as _;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context as _, bail};

use crate::confirmation::{Confirmation, confirm};
use crate::display_text::display_name;

/// macOS's command that changes file flags. The standard library can only read them.
const CHANGE_FLAGS_COMMAND: &str = "/usr/bin/chflags";

/// The file flag behind Locked in the Finder's Get Info: `UF_IMMUTABLE` in macOS's
/// `sys/stat.h`.
const LOCKED_FLAG: u32 = 0x0000_0002;

/// Whether a file is protected from changes and deletion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lock {
    Locked,
    Unlocked,
}

impl Lock {
    /// `chflags`'s name for this state.
    fn flag_name(self) -> &'static str {
        match self {
            Self::Locked => "uchg",
            Self::Unlocked => "nouchg",
        }
    }
}

/// Asks the user to confirm moving `paths` to the Trash, with `title` and
/// `description`. Says so if some are locked, since [`move_to_trash`] unlocks them.
pub fn confirm_trash(title: &str, description: &str, paths: &[PathBuf]) -> Confirmation {
    let locked = locked_among(paths);
    let warning = match locked.as_slice() {
        [] => return confirm(title, description, "Move to Trash"),
        [path] => format!(
            "{} is locked, maybe protected on the camera. It will be unlocked first.",
            display_name(path)
        ),
        _ => format!(
            "{} of the files are locked, maybe protected on the camera. They will be \
             unlocked first.",
            locked.len()
        ),
    };
    let description = format!("{warning}\n\n{description}");
    confirm(title, &description, "Unlock and Move to Trash")
}

/// Moves `paths` to the Trash, unlocking locked ones first. Call only once the user
/// agreed to that in [`confirm_trash`].
///
/// # Errors
///
/// Returns an error if a file can't be unlocked or moved. Some may have moved by then;
/// those that stayed are locked again.
pub fn move_to_trash(paths: &[PathBuf]) -> anyhow::Result<()> {
    let locked = locked_among(paths);
    let moved = set_lock(&locked, Lock::Unlocked)
        .and_then(|()| trash::delete_all(paths).context("the Finder cannot move them"));
    if moved.is_err() {
        let stayed: Vec<PathBuf> = locked.into_iter().filter(|path| path.exists()).collect();
        if let Err(error) = set_lock(&stayed, Lock::Locked) {
            tracing::warn!("Cannot lock the files again: {error:#}");
        }
    }
    moved
}

/// The files of `paths` that are locked.
fn locked_among(paths: &[PathBuf]) -> Vec<PathBuf> {
    let is_locked = |path: &&PathBuf| {
        // One that can't be read is left for the move to report.
        fs::symlink_metadata(path).is_ok_and(|metadata| metadata.st_flags() & LOCKED_FLAG != 0)
    };
    paths.iter().filter(is_locked).cloned().collect()
}

/// Locks or unlocks `paths`.
fn set_lock(paths: &[PathBuf], lock: Lock) -> anyhow::Result<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let output = Command::new(CHANGE_FLAGS_COMMAND)
        .arg(lock.flag_name())
        .args(paths)
        .output()
        .with_context(|| format!("cannot run `{CHANGE_FLAGS_COMMAND}`"))?;
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        bail!("cannot change the files' lock: {}", message.trim());
    }
    tracing::info!("Set {} files to {lock:?}", paths.len());
    Ok(())
}
