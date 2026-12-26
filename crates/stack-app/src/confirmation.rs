//! Asking the user to confirm something that can't simply be undone.

use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

/// What the user answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirmation {
    Confirmed,
    Cancelled,
}

/// Shows a native dialog with `title` and `description`, asking whether to go on.
/// `confirm_button` names what that does.
pub fn confirm(title: &str, description: &str, confirm_button: &str) -> Confirmation {
    let answer = MessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title(title)
        .set_description(description)
        .set_buttons(MessageButtons::OkCancelCustom(
            confirm_button.to_owned(),
            "Cancel".to_owned(),
        ))
        .show();
    match answer {
        MessageDialogResult::Custom(label) if label == confirm_button => Confirmation::Confirmed,
        _ => Confirmation::Cancelled,
    }
}
