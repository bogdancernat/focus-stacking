//! The inspector's Output settings: choosing the folder Custom saves in.

use super::StackerApp;

impl StackerApp {
    /// Asks for the folder that Save To's Custom saves in, starting in the one chosen
    /// before, then chooses Custom. Leaves everything as it was if the user cancels.
    pub(super) fn choose_output_folder(&mut self) {
        let start = self
            .output
            .custom_folder
            .as_deref()
            .or(self.folder.as_ref().map(|folder| folder.path.as_path()));
        let mut dialog = rfd::FileDialog::new().set_title("Save Exported TIFFs In");
        if let Some(start) = start {
            dialog = dialog.set_directory(start);
        }
        // The native dialog is modal, so blocking this frame until it closes is fine.
        let Some(folder) = dialog.pick_folder() else {
            return;
        };
        tracing::info!("Exports go to {}", folder.display());
        self.output.choose_custom_folder(folder);
    }
}
