//! Desktop entry point: sets up logging and opens the main window.

mod app;
mod background_job;
mod blurred_copy;
mod brush_settings;
mod cache_folder;
mod camera_look;
mod confirmation;
mod display_text;
mod excluded_frames;
mod export;
mod export_name;
mod exported_files;
mod finder;
mod focus_areas;
mod folder_snapshot;
mod folder_summaries;
mod folder_watch;
mod former_name;
mod found_result;
mod frame_contributions;
mod frame_preview;
mod image_pile;
mod library_folders;
mod loaded_result;
mod look_previews;
mod notice;
mod opened_folder;
mod output_folder;
mod output_settings;
mod preview_source;
mod result_display;
mod result_freshness;
mod result_thumbnails;
mod result_view;
mod retouch_overlays;
mod retouch_session;
mod retouch_source;
mod retouch_view;
mod scanned_folder;
mod selected_entries;
mod selection;
mod shown_result;
mod stack_filter;
mod stack_moves;
mod stack_names;
mod stack_queue;
mod stack_request;
mod stack_result;
mod stack_run;
mod stacked;
mod stacking_gpu;
mod texture_with_thumbnail;
mod thumbnails;
mod tile_size;
mod trash_files;
mod ui;
mod view_mode;
mod viewer_look;
mod viewer_texture;

use std::sync::Arc;

use app::StackerApp;
use eframe::egui;
use eframe::egui_wgpu::wgpu::DeviceDescriptor;
use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetupCreateNew};

fn main() -> eframe::Result {
    init_logging();
    tracing::info!("{} v{} starting", stack_core::APP_NAME, stack_core::VERSION);
    former_name::move_saved_folders();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(stack_core::APP_NAME)
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([900.0, 600.0])
            .with_icon(app_icon()),
        // wgpu uses Metal on macOS. Stacking opens its own device on the same GPU.
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: wgpu_options(),
        // The bundled fonts cover all UI text. Without the `system_fonts` feature the
        // fallback finds nothing and only logs once, at egui's ⌥ probe for shortcut labels.
        system_font_fallback: false,
        ..Default::default()
    };

    eframe::run_native(
        stack_core::APP_NAME,
        options,
        Box::new(|creation_context| Ok(Box::new(StackerApp::new(creation_context)))),
    )
}

/// The app icon, 512 px. Rendered by `assets/icon/render_icon.swift`.
const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon/app-icon.png");

/// The Dock icon. Without one, eframe replaces the icon at runtime with its own egui
/// logo, even inside the `.app` bundle.
fn app_icon() -> egui::IconData {
    match eframe::icon_data::from_png_bytes(APP_ICON_PNG) {
        Ok(icon) => icon,
        Err(error) => {
            tracing::warn!("cannot decode the app icon: {error}");
            // An empty icon keeps the bundle's icon instead of egui's logo.
            egui::IconData::default()
        }
    }
}

/// Opens the UI's GPU device with the adapter's full limits, so the viewer can show
/// images larger than wgpu's default 8192 px texture limit.
fn wgpu_options() -> WgpuConfiguration {
    let setup = WgpuSetupCreateNew {
        device_descriptor: Arc::new(|adapter| DeviceDescriptor {
            label: Some("focus stacker"),
            required_limits: adapter.limits(),
            ..Default::default()
        }),
        ..WgpuSetupCreateNew::without_display_handle()
    };
    WgpuConfiguration {
        wgpu_setup: setup.into(),
        ..Default::default()
    }
}

/// Logs to stderr. Override the level with e.g. `RUST_LOG=debug`.
fn init_logging() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    tracing_subscriber::fmt().with_env_filter(filter).init();
}
