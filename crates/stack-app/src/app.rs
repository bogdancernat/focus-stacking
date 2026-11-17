//! Top-level application state and the per-frame UI entry point.

mod deleting;
mod details;
mod exporting;
mod folder;
mod frames;
mod messages;
mod stacking;
mod viewing;

use std::path::Path;

use eframe::egui;
use egui::UiBuilder;
use stack_core::{GpuContext, ResultCache, StackSettings};

use crate::cache_folder;
use crate::export::Export;
use crate::opened_folder::OpenedFolder;
use crate::stack_result::StackResults;
use crate::stack_run::StackRun;
use crate::ui;
use crate::ui::glass::{Glass, PlacedImage};
use crate::ui::inspector::{Inspector, InspectorAction};
use crate::ui::stack_controls::StackAction;
use crate::ui::status_bar::{Status, StatusAction};
use crate::ui::viewport::Viewport;
use crate::view_mode::ViewMode;

/// Storage key of the folder that was open when the app last closed.
const LAST_FOLDER_KEY: &str = "last_folder";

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
    /// The finished stacks of the opened folder.
    results: StackResults,
    /// Where finished stacks are kept on disk, so they needn't stay in memory.
    cache: ResultCache,
    /// The result being saved, if any.
    export: Option<Export>,
    /// Whether the viewer shows a frame, the result or the depth map.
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
        let cache = cache_folder::result_cache();
        tracing::info!("Caching results in {}", cache.folder().display());

        let mut app = Self {
            gpu,
            last_error: None,
            notice: None,
            folder: None,
            settings: StackSettings::default(),
            stack_run: None,
            results: StackResults::default(),
            cache,
            export: None,
            view: ViewMode::default(),
            viewport: Viewport::default(),
        };
        let last_folder = creation_context
            .storage
            .and_then(|storage| storage.get_string(LAST_FOLDER_KEY));
        if let Some(path) = last_folder.and_then(|path| Self::reopenable(Path::new(&path))) {
            app.open_folder(path, &creation_context.egui_ctx);
        }
        app
    }

    fn handle_inspector_action(&mut self, action: InspectorAction, egui_ctx: &egui::Context) {
        match action {
            InspectorAction::Stack(StackAction::Start) => self.start_stacking(egui_ctx),
            InspectorAction::Stack(StackAction::Cancel) => self.cancel_stacking(),
            InspectorAction::Export => self.start_export(egui_ctx),
            InspectorAction::ExcludeUnusedFrames => self.exclude_unused_frames(),
        }
    }

    /// Shows the panels as glass and the viewer between them, and handles what the user
    /// did in them. Returns the image the viewer placed on the canvas.
    fn show_panels(&mut self, ui: &mut egui::Ui, glass: &mut Glass) -> Option<PlacedImage> {
        let gpu_name = self
            .gpu
            .as_ref()
            .map_or("No GPU renderer", GpuContext::name);
        let status = Status {
            progress: self.stack_run.as_ref().and_then(StackRun::progress),
            last_error: self.last_error.as_deref(),
            notice: self.notice.as_deref(),
        };
        if let Some(StatusAction::DismissError) = ui::status_bar::show(ui, glass, gpu_name, &status)
        {
            self.last_error = None;
        }
        // The side panels run from top to status bar; the filmstrip sits between them.
        let library_action = ui::library::show(ui, glass, self.folder.as_ref(), &self.results);
        let inspector = Inspector {
            stack: self.stack_button(),
            export: self.export_button(),
            details: self.selection_details(),
            unused_frames: self.unused_included_frames().len(),
        };
        let inspector_action = ui::inspector::show(ui, glass, &mut self.settings, &inspector);
        let strip = self.filmstrip();
        let filmstrip_action = ui::filmstrip::show(ui, glass, strip.as_ref());
        // A copy, because the result view borrows the whole app.
        let mut viewport = self.viewport;
        let result = self.result_view();
        let viewer = ui::viewer::show(
            ui,
            glass,
            self.folder.as_ref(),
            self.view,
            result,
            &mut viewport,
        );
        self.viewport = viewport;

        if let Some(view) = viewer.picked {
            self.view = view;
        }
        if let Some(action) = filmstrip_action {
            self.handle_filmstrip_action(action, ui.ctx());
        }
        if let Some(action) = library_action {
            self.handle_library_action(action, ui.ctx());
        }
        if let Some(action) = inspector_action {
            self.handle_inspector_action(action, ui.ctx());
        }
        viewer.image
    }
}

impl eframe::App for StackerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.open_dropped_folder(ui);
        self.poll_folder(ui.ctx());
        self.poll_stack_run(ui.ctx());
        self.follow_selected_result(ui.ctx());
        self.poll_export();
        self.switch_view_on_keys(ui);

        let mut glass = Glass::new(ui);
        let floating_area = UiBuilder::new().max_rect(glass.floating_area());
        let image = ui
            .scope_builder(floating_area, |ui| self.show_panels(ui, &mut glass))
            .inner;
        glass.paint(image);
        ui::drop_overlay::show(ui.ctx());
    }

    /// Remembers the open folder for the next start. eframe remembers the window size.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Some(folder) = &self.folder {
            // A path that isn't valid UTF-8 comes back altered and is then not reopened.
            storage.set_string(LAST_FOLDER_KEY, folder.path.to_string_lossy().into_owned());
        }
    }
}
