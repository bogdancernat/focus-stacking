//! Opens the GPU device that stacking runs on, beside the one that draws the UI.

use stack_core::GpuContext;

/// Opens a device for stacking on the GPU eframe draws with.
///
/// Stacking gets its own device rather than eframe's: a window resize waits for the
/// window's device to go idle, and wgpu aborts the app when a stack submits work
/// during that wait. Returns `None`, and logs why, when stacking is unavailable.
pub fn open(creation_context: &eframe::CreationContext<'_>) -> Option<GpuContext> {
    let Some(render_state) = &creation_context.wgpu_render_state else {
        tracing::warn!("No wgpu renderer: stacking is unavailable");
        return None;
    };
    match GpuContext::open_on(&render_state.adapter) {
        Ok(gpu) => {
            tracing::info!(
                "Using GPU {}, max buffer {}",
                gpu.name(),
                gpu.max_buffer_size()
            );
            Some(gpu)
        }
        Err(error) => {
            let error = anyhow::Error::new(error);
            tracing::warn!("Stacking is unavailable: {error:#}");
            None
        }
    }
}
