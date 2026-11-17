//! Logging what a folder scan found, so the user can paste it into a bug report.

use stack_core::Frame;

use super::ScannedFolder;
use crate::display_text::{display_name, error_message};

impl ScannedFolder {
    /// Logs what grouping found, so the user can paste it into a bug report.
    pub(super) fn log_groups(&self) {
        for (index, stack) in self.groups.stacks.iter().enumerate() {
            let first_shot = stack.first_shot().map(|shot| shot.0);
            tracing::info!(
                "Stack {}: {} frames, first shot {first_shot:?}",
                index + 1,
                stack.frames.len()
            );
            log_frames(&stack.frames);
        }

        tracing::info!("{} single images", self.groups.singles.len());
        log_frames(&self.groups.singles);

        for file in &self.unreadable {
            let name = display_name(&file.path);
            let message = error_message(&file.error);
            tracing::warn!("{name}: cannot read metadata: {message}");
        }
    }
}

fn log_frames(frames: &[Frame]) {
    for frame in frames {
        tracing::debug!("  {}: {:?}", display_name(&frame.path), frame.info);
    }
}
