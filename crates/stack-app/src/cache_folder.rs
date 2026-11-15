//! Where the app keeps its result cache, and how big it may grow.

use std::env;

use stack_core::{ByteSize, ResultCache};

/// Subfolder for stacked results, apart from other cached data later features may add.
const RESULTS_FOLDER: &str = "results";

/// Most disk space the result cache may take: 10 GB, about 60 results of 20 MP at
/// 160 MB each. Small next to the RAW files of the stacks themselves.
const RESULT_CACHE_LIMIT: ByteSize = ByteSize(10 * 1024 * 1024 * 1024);

/// The result cache in `~/Library/Caches/Focus Stacker/results`, macOS's place for
/// data an app can rebuild. Falls back to the temporary folder if the home folder is
/// unknown.
pub fn result_cache() -> ResultCache {
    let caches = match env::home_dir() {
        Some(home) => home.join("Library").join("Caches"),
        None => env::temp_dir(),
    };
    let folder = caches.join(stack_core::APP_NAME).join(RESULTS_FOLDER);
    ResultCache::new(folder, RESULT_CACHE_LIMIT)
}
