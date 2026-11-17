//! The camera look: tone curves that match a decoded image to the JPEG the camera
//! embedded in its RAW file, so the viewer shows it the way the thumbnails do.

use std::path::Path;
use std::time::Instant;

use anyhow::Context as _;
use stack_core::{LinearImage, ToneCurves, ToneTarget};

use crate::display_text::display_name;

/// Fits curves that give `linear` the tones of the JPEG embedded in the RAW file at
/// `path`, which shows the same scene.
///
/// Returns `None`, after logging why, when that JPEG can't be read or matched.
/// The viewer then shows only the neutral rendering.
pub fn fit_to_embedded(path: &Path, linear: &LinearImage) -> Option<ToneCurves> {
    let target = read_target(path)?;
    fit(linear, &target, &display_name(path))
}

/// Measures the tones of the JPEG embedded in the RAW file at `path`.
///
/// Returns `None`, after logging why, when that JPEG can't be read or is empty.
pub fn read_target(path: &Path) -> Option<ToneTarget> {
    let name = display_name(path);
    let read = stack_core::read_embedded_preview(path).context("cannot read the embedded preview");
    let jpeg = match read {
        Ok(jpeg) => jpeg,
        Err(error) => {
            tracing::warn!("{name}: no camera look: {error:#}");
            return None;
        }
    };
    let target = ToneTarget::of(&jpeg);
    if target.is_none() {
        tracing::warn!("{name}: no camera look: the embedded preview is empty");
    }
    target
}

/// Fits curves that give `linear`, named `name` in the log, the tones of `target`.
///
/// Returns `None`, after logging why, when `linear` has no pixels to match.
pub fn fit(linear: &LinearImage, target: &ToneTarget, name: &str) -> Option<ToneCurves> {
    let started = Instant::now();
    let curves = ToneCurves::fit(linear, target);
    match curves {
        Some(_) => tracing::debug!(
            "{name}: fitted the camera look in {:.0?}",
            started.elapsed()
        ),
        None => tracing::warn!("{name}: no camera look: the image has no finite pixels"),
    }
    curves
}
