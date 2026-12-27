//! Top-level application state and the per-frame UI entry point.

mod actions;
mod batch;
mod deleting;
mod deleting_frames;
mod deleting_singles;
mod details;
mod export_record;
mod exporting;
mod folder;
mod folder_library;
mod folder_summary;
mod frames;
mod kept_retouches;
mod library_thumbnails;
mod messages;
mod naming;
mod output;
mod painting;
mod panels;
mod persistence;
mod rescanning;
mod result_badges;
mod retouching;
mod stack_offer;
mod stacking;
mod starting_retouch;
mod viewing;

use eframe::egui;
use egui::UiBuilder;
use kept_retouches::RetouchedRefresh;
use stack_core::{GpuContext, ResultCache, StackSettings};

use crate::brush_settings::BrushSettings;
use crate::cache_folder;
use crate::export::Export;
use crate::exported_files::ExportedFiles;
use crate::folder_summaries::FolderSummaries;
use crate::library_folders::LibraryFolders;
use crate::notice::Notice;
use crate::opened_folder::OpenedFolder;
use crate::output_settings::OutputSettings;
use crate::retouch_session::RetouchSession;
use crate::stack_names::StackNames;
use crate::stack_queue::StackQueue;
use crate::stack_result::StackResults;
use crate::stack_run::StackRun;
use crate::stacking_gpu;
use crate::tile_size::TileSize;
use crate::ui;
use crate::ui::glass::Glass;
use crate::ui::viewport::Viewport;
use crate::view_mode::{ViewMode, ViewerLayout};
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
    /// Whether the viewer shows one image or the shown folder's stacks side by side.
    layout: ViewerLayout,
    /// How big the grid draws its tiles, remembered between runs.
    tile_size: TileSize,
    /// The viewer's zoom and pan, shared by frames and results so they can be compared.
    viewport: Viewport,
    /// The shown result being retouched, if it is.
    retouch: Option<RetouchSession>,
    /// The retouching brush, kept from one result to the next.
    brush: BrushSettings,
    /// Results whose thumbnails are made again after retouching.
    retouched_refreshes: Vec<RetouchedRefresh>,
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
            layout: ViewerLayout::default(),
            tile_size: TileSize::default(),
            viewport: Viewport::default(),
            retouch: None,
            brush: BrushSettings::default(),
            retouched_refreshes: Vec::new(),
        };
        app.restore(creation_context.storage, &creation_context.egui_ctx);
        app
    }
}

impl eframe::App for StackerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.add_dropped_folders(ui);
        self.poll_folder(ui.ctx());
        self.poll_stack_run(ui.ctx());
        self.follow_selected_result(ui.ctx());
        self.follow_retouch(ui.ctx());
        self.poll_retouched_refreshes(ui.ctx());
        self.follow_result_thumbnails(ui.ctx());
        self.poll_export();
        self.handle_retouch_keys(ui);
        self.switch_view_on_keys(ui);
        self.delete_on_key(ui);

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
