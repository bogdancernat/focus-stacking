//! Top-level application state and the per-frame UI entry point.

use eframe::egui;
use stack_core::StackSettings;

use crate::opened_folder::OpenedFolder;
use crate::ui;
use crate::ui::library::LibraryAction;

/// Everything the GUI needs to remember between frames.
pub struct StackerApp {
    /// Name of the GPU in use, shown in the status bar.
    gpu_name: String,
    /// The most recent error, shown in the status bar until replaced or a new
    /// folder is opened.
    /// Errors are shown, never panicked on: one bad file must not crash the app.
    last_error: Option<String>,
    /// The folder shown in the library, once the user has opened one.
    folder: Option<OpenedFolder>,
    /// The settings in the inspector, used for the next stack.
    settings: StackSettings,
}

impl StackerApp {
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        ui::theme::apply(&creation_context.egui_ctx);

        let gpu_name = describe_gpu(creation_context);
        tracing::info!("Using GPU: {gpu_name}");

        Self {
            gpu_name,
            last_error: None,
            folder: None,
            settings: StackSettings::default(),
        }
    }

    fn poll_folder(&mut self, egui_ctx: &egui::Context) {
        let Some(folder) = &mut self.folder else {
            return;
        };
        if let Err(error) = folder.poll(egui_ctx) {
            self.folder = None;
            self.show_error(&error);
        }
    }

    fn pick_and_open_folder(&mut self, egui_ctx: &egui::Context) {
        let mut dialog = rfd::FileDialog::new().set_title("Open Folder");
        if let Some(folder) = &self.folder {
            dialog = dialog.set_directory(&folder.path);
        }

        // The native dialog is modal, so blocking this frame until it closes is fine.
        let Some(path) = dialog.pick_folder() else {
            return;
        };

        match OpenedFolder::open(path, egui_ctx) {
            Ok(folder) => {
                // Replacing the old folder drops its scan job, which cancels it.
                self.folder = Some(folder);
                self.last_error = None;
            }
            Err(error) => self.show_error(&error),
        }
    }

    fn handle_library_action(&mut self, action: LibraryAction, egui_ctx: &egui::Context) {
        let folder = self.folder.as_mut();
        match (action, folder) {
            (LibraryAction::OpenFolder, _) => self.pick_and_open_folder(egui_ctx),
            (LibraryAction::SelectStack(index), Some(folder)) => {
                folder.select_stack(index, egui_ctx);
            }
            (LibraryAction::SelectSingle(index), Some(folder)) => {
                folder.select_single(index, egui_ctx);
            }
            // No folder is open, so there is nothing to select.
            (_, None) => {}
        }
    }

    fn show_error(&mut self, error: &anyhow::Error) {
        tracing::error!("{error:#}");
        self.last_error = Some(format!("{error:#}"));
    }
}

impl eframe::App for StackerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_folder(ui.ctx());
        let selection = self.folder.as_ref().and_then(|folder| folder.selection);

        ui::status_bar::show(ui, &self.gpu_name, self.last_error.as_deref());
        let picked_frame = ui::filmstrip::show(ui, self.folder.as_ref());
        let library_action = ui::library::show(ui, self.folder.as_ref());
        ui::inspector::show(ui, selection, &mut self.settings);
        ui::viewer::show(ui, self.folder.as_ref());

        if let (Some(frame), Some(folder)) = (picked_frame, &mut self.folder) {
            folder.select_frame(frame, ui.ctx());
        }
        if let Some(action) = library_action {
            self.handle_library_action(action, ui.ctx());
        }
    }
}

/// Returns a short description such as "Apple M1 Max (Metal)".
fn describe_gpu(creation_context: &eframe::CreationContext<'_>) -> String {
    let Some(render_state) = &creation_context.wgpu_render_state else {
        return "No GPU renderer".to_owned();
    };

    let info = render_state.adapter.get_info();
    format!("{} ({:?})", info.name, info.backend)
}
