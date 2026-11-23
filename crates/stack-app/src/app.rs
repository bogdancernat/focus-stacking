//! Top-level application state and the per-frame UI entry point.

mod actions;
mod batch;
mod deleting;
mod details;
mod export_record;
mod exporting;
mod folder;
mod folder_library;
mod folder_summary;
mod frames;
mod library_thumbnails;
mod messages;
mod naming;
mod output;
mod persistence;
mod result_badges;
mod stack_offer;
mod stacking;
mod viewing;

use eframe::egui;
use egui::UiBuilder;
use stack_core::{GpuContext, ResultCache, StackSettings};

use crate::cache_folder;
use crate::export::Export;
use crate::exported_files::ExportedFiles;
use crate::folder_summaries::FolderSummaries;
use crate::library_folders::LibraryFolders;
use crate::notice::Notice;
use crate::opened_folder::OpenedFolder;
use crate::output_settings::OutputSettings;
use crate::stack_names::StackNames;
use crate::stack_queue::StackQueue;
use crate::stack_result::StackResults;
use crate::stack_run::StackRun;
use crate::stacking_gpu;
use crate::ui;
use crate::ui::glass::{Glass, PlacedImage};
use crate::ui::inspector::Inspector;
use crate::ui::viewport::Viewport;
use crate::view_mode::{ViewChoice, ViewMode};
use crate::viewer_look::ViewerLook;

/// Everything the GUI needs to remember between frames.
pub struct StackerApp {
    /// Stacking's own device on the GPU that draws the UI. `None` without a wgpu
    /// renderer or when the device cannot be opened.
    gpu: Option<GpuContext>,
    /// The most recent error, shown in the toast until dismissed, replaced or a new
    /// folder is opened.
    /// Errors are shown, never panicked on: one bad file must not crash the app.
    last_error: Option<String>,
    /// The most recent notice, such as a finished or cancelled stack, until it fades.
    notice: Option<Notice>,
    /// The folders in the library, remembered between runs.
    library_folders: LibraryFolders,
    /// What each library folder held when last shown, remembered between runs.
    folder_summaries: FolderSummaries,
    /// The library folder shown, once the user has picked one.
    folder: Option<OpenedFolder>,
    /// The settings in the inspector, used for the next stack.
    settings: StackSettings,
    /// Where Export saves TIFFs, as the inspector's Output section sets it.
    output: OutputSettings,
    /// The stack being stacked, if any.
    stack_run: Option<StackRun>,
    /// The selected stacks still to stack, while several are stacked one after another.
    queue: Option<StackQueue>,
    /// The finished stacks of the opened folder.
    results: StackResults,
    /// The names the user gave stacks, in any folder.
    stack_names: StackNames,
    /// Where finished stacks are kept on disk, so they needn't stay in memory.
    cache: ResultCache,
    /// The result being saved, if any.
    export: Option<Export>,
    /// The file each stack was last exported to, in any folder.
    exported_files: ExportedFiles,
    /// Whether the viewer shows a frame, the result or the depth map.
    view: ViewMode,
    /// Whether the viewer shows the camera look or images as they will be exported.
    look: ViewerLook,
    /// The viewer's zoom and pan, shared by frames and results so they can be compared.
    viewport: Viewport,
}

impl StackerApp {
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        ui::theme::apply(&creation_context.egui_ctx);

        let gpu = stacking_gpu::open(creation_context);
        let cache = cache_folder::result_cache();
        tracing::info!("Caching results in {}", cache.folder().display());

        let mut app = Self {
            gpu,
            last_error: None,
            notice: None,
            library_folders: LibraryFolders::default(),
            folder_summaries: FolderSummaries::default(),
            folder: None,
            settings: StackSettings::default(),
            output: OutputSettings::default(),
            stack_run: None,
            queue: None,
            results: StackResults::default(),
            stack_names: StackNames::default(),
            cache,
            export: None,
            exported_files: ExportedFiles::default(),
            view: ViewMode::default(),
            look: ViewerLook::default(),
            viewport: Viewport::default(),
        };
        app.restore(creation_context.storage, &creation_context.egui_ctx);
        app
    }

    /// Shows the panels as glass and the viewer between them, and handles what the user
    /// did in them. Returns the image the viewer placed on the canvas.
    fn show_panels(&mut self, ui: &mut egui::Ui, glass: &mut Glass) -> Option<PlacedImage> {
        // The side panels run the window's full height; the filmstrip sits between them.
        let library_action = ui::library::show(ui, glass, &self.library());
        let inspector = Inspector {
            footer: self.inspector_footer(),
            details: self.selection_details(),
            unused_frames: self.unused_included_frames().len(),
        };
        let inspector_action =
            ui::inspector::show(ui, glass, &mut self.settings, &mut self.output, &inspector);
        let strip = self.filmstrip();
        let filmstrip_action = ui::filmstrip::show(ui, glass, strip.as_ref());
        // A copy, because the result view borrows the whole app.
        let mut viewport = self.viewport;
        let result = self.result_view();
        let viewer = ui::viewer::show(
            ui,
            glass,
            self.folder.as_ref(),
            ViewChoice {
                mode: self.view,
                look: self.look,
            },
            result,
            &mut viewport,
            self.gpu_name(),
        );
        self.viewport = viewport;
        let toast_action = ui::toast::show(ui.ctx(), glass, viewer.area, &self.messages());

        if let Some(look) = viewer.look {
            self.look = look;
        }
        if let Some(action) = toast_action {
            self.handle_toast_action(action);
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
        self.add_dropped_folders(ui);
        self.poll_folder(ui.ctx());
        self.poll_stack_run(ui.ctx());
        self.follow_selected_result(ui.ctx());
        self.follow_result_thumbnails(ui.ctx());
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

    /// Remembers the library, the open folder and the stacks' names for the next start. eframe
    /// remembers the window size.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.save_state(storage);
    }
}
