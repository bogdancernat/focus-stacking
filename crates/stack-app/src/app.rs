//! Top-level application state and the per-frame UI entry point.

mod stacking;

use eframe::egui;
use egui::{Key, Modifiers};
use stack_core::{GpuContext, StackSettings};

use crate::opened_folder::OpenedFolder;
use crate::stack_result::StackResult;
use crate::stack_run::StackRun;
use crate::ui;
use crate::ui::library::LibraryAction;
use crate::ui::stack_controls::StackAction;
use crate::ui::status_bar::Status;
use crate::ui::viewport::Viewport;
use crate::view_mode::ViewMode;

/// Everything the GUI needs to remember between frames.
pub struct StackerApp {
    /// The GPU that draws the UI, shared with stacking. `None` without a wgpu renderer.
    gpu: Option<GpuContext>,
    /// The most recent error, shown in the status bar until replaced or a new
    /// folder is opened.
    /// Errors are shown, never panicked on: one bad file must not crash the app.
    last_error: Option<String>,
    /// The most recent notice, such as a finished or cancelled stack.
    notice: Option<String>,
    /// The folder shown in the library, once the user has opened one.
    folder: Option<OpenedFolder>,
    /// The settings in the inspector, used for the next stack.
    settings: StackSettings,
    /// The stack being stacked, if any.
    stack_run: Option<StackRun>,
    /// The latest finished stack.
    result: Option<StackResult>,
    /// Whether the viewer shows a frame or the result.
    view: ViewMode,
    /// The viewer's zoom and pan, shared by frames and results so they can be compared.
    viewport: Viewport,
}

impl StackerApp {
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        ui::theme::apply(&creation_context.egui_ctx);

        let gpu = creation_context
            .wgpu_render_state
            .as_ref()
            .map(|render_state| {
                let info = render_state.adapter.get_info();
                GpuContext::from_device(
                    render_state.device.clone(),
                    render_state.queue.clone(),
                    &info,
                )
            });
        match &gpu {
            Some(gpu) => tracing::info!(
                "Using GPU {}, max buffer {}",
                gpu.name(),
                gpu.max_buffer_size()
            ),
            None => tracing::warn!("No wgpu renderer: stacking is unavailable"),
        }

        Self {
            gpu,
            last_error: None,
            notice: None,
            folder: None,
            settings: StackSettings::default(),
            stack_run: None,
            result: None,
            view: ViewMode::default(),
            viewport: Viewport::default(),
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
                // Replacing the old folder drops its scan job and its stack run,
                // which cancels them.
                self.folder = Some(folder);
                self.stack_run = None;
                self.result = None;
                self.viewport = Viewport::Fit;
                self.last_error = None;
                self.notice = None;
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

    /// Switches between Frame and Result on <kbd>Space</kbd>, and to the depth map
    /// and back on <kbd>D</kbd>, when the selected stack has a result. Runs before any
    /// panel, so a focused button never also takes Space as a click.
    fn switch_view_on_keys(&mut self, ui: &egui::Ui) {
        let result = self.result_view();
        if result.is_none() {
            return;
        }
        let shown = self.view.shown_with(result);
        let (space, d) = ui.input_mut(|input| {
            (
                input.consume_key(Modifiers::NONE, Key::Space),
                input.consume_key(Modifiers::NONE, Key::D),
            )
        });
        if space {
            self.view = shown.after_space();
        } else if d {
            // The depth map exists once stacking finished; until then D does nothing.
            self.view = shown.after_d().shown_with(result);
        }
    }

    fn show_error(&mut self, error: &anyhow::Error) {
        tracing::error!("{error:#}");
        self.last_error = Some(format!("{error:#}"));
        self.notice = None;
    }

    fn show_notice(&mut self, notice: String) {
        tracing::info!("{notice}");
        self.notice = Some(notice);
    }
}

impl eframe::App for StackerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_folder(ui.ctx());
        self.poll_stack_run(ui.ctx());
        self.switch_view_on_keys(ui);

        let gpu_name = self
            .gpu
            .as_ref()
            .map_or("No GPU renderer", GpuContext::name);
        let status = Status {
            progress: self.stack_run.as_ref().and_then(StackRun::progress),
            last_error: self.last_error.as_deref(),
            notice: self.notice.as_deref(),
        };
        ui::status_bar::show(ui, gpu_name, &status);
        let picked_frame = ui::filmstrip::show(ui, self.folder.as_ref());
        let library_action = ui::library::show(ui, self.folder.as_ref());
        let button = self.stack_button();
        let stack_action = ui::inspector::show(ui, &mut self.settings, &button);
        // A copy, because the result view borrows the whole app.
        let mut viewport = self.viewport;
        let result = self.result_view();
        let picked_view =
            ui::viewer::show(ui, self.folder.as_ref(), self.view, result, &mut viewport);
        self.viewport = viewport;

        if let Some(view) = picked_view {
            self.view = view;
        }
        if let (Some(frame), Some(folder)) = (picked_frame, &mut self.folder) {
            folder.select_frame(frame, ui.ctx());
            // Picking a frame means looking at frames.
            self.view = ViewMode::Frame;
        }
        if let Some(action) = library_action {
            self.handle_library_action(action, ui.ctx());
        }
        match stack_action {
            Some(StackAction::Start) => self.start_stacking(ui.ctx()),
            Some(StackAction::Cancel) => self.cancel_stacking(),
            None => {}
        }
    }
}
