//! Where the app keeps its result cache.

use std::env;
use std::path::PathBuf;

/// Subfolder for stacked results, apart from other cached data later features may add.
const RESULTS_FOLDER: &str = "results";

/// `~/Library/Caches/Focus Stacker/results`: macOS's place for data an app can rebuild.
/// Falls back to the temporary folder if the home folder is unknown.
pub fn result_cache_folder() -> PathBuf {
    let caches = match env::home_dir() {
        Some(home) => home.join("Library").join("Caches"),
        None => env::temp_dir(),
    };
    caches.join(stack_core::APP_NAME).join(RESULTS_FOLDER)
}
