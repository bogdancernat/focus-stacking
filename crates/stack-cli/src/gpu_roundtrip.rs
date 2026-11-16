//! The hidden `gpu-roundtrip` command: decodes a RAW file, sends it to the GPU and back,
//! and saves it, to check that GPU uploads and read-backs lose nothing.

use std::path::Path;
use std::time::Instant;

use anyhow::Context as _;
use stack_core::{GpuContext, GpuImage};

/// Decodes `raw_path`, copies the image to the GPU and back, and saves it at `tiff_path`.
pub fn run(raw_path: &Path, tiff_path: &Path) -> anyhow::Result<()> {
    let gpu = GpuContext::headless()?;
    let image = stack_core::decode_raw(raw_path)
        .with_context(|| format!("cannot decode {}", raw_path.display()))?;

    let started = Instant::now();
    let on_gpu = GpuImage::upload(&gpu, &image)?;
    drop(image);
    let uploaded_in = started.elapsed();
    let image = on_gpu.read_back(&gpu)?;
    tracing::info!(
        "Uploaded {} in {uploaded_in:.0?}, read back in {:.0?}",
        on_gpu.size(),
        started.elapsed() - uploaded_in
    );

    stack_core::write_tiff(&image, None, tiff_path)
        .with_context(|| format!("cannot save {}", tiff_path.display()))
}
