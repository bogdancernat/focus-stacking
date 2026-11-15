//! Desktop entry point: sets up logging and opens the main window.

mod app;
mod background_job;
mod display_text;
mod frame_preview;
mod opened_folder;
mod preview_source;
mod scanned_folder;
mod selection;
mod thumbnails;
mod ui;

use app::StackerApp;
use eframe::egui;

fn main() -> eframe::Result {
    init_logging();
    tracing::info!("{} v{} starting", stack_core::APP_NAME, stack_core::VERSION);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(stack_core::APP_NAME)
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([900.0, 600.0]),
        // wgpu uses Metal on macOS. We will reuse the same GPU device for stacking.
        renderer: eframe::Renderer::Wgpu,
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

/// Logs to stderr. Override the level with e.g. `RUST_LOG=debug`.
fn init_logging() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    tracing_subscriber::fmt().with_env_filter(filter).init();
}
