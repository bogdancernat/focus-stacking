//! The `convert` command: decodes one RAW file and saves it as a 16-bit TIFF.

use std::path::Path;

use anyhow::Context as _;

/// Decodes the RAW file at `raw_path` and saves it at `tiff_path`.
pub fn run(raw_path: &Path, tiff_path: &Path) -> anyhow::Result<()> {
    let image = stack_core::decode_raw(raw_path)
        .with_context(|| format!("cannot decode {}", raw_path.display()))?;
    stack_core::write_tiff(&image, None, tiff_path)
        .with_context(|| format!("cannot save {}", tiff_path.display()))
}
