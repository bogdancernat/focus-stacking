//! An on-disk cache of finished stacks, so results needn't stay in memory.

mod cache_error;
mod cache_key;
mod cached_result;
mod eviction;
mod placements_format;
mod result_cache;
mod result_header;
mod result_placements;
mod result_retouches;
mod result_thumbnail;
mod retouches_format;

pub use cache_error::CacheError;
pub use cache_key::CacheKey;
pub use cached_result::CachedResult;
pub use result_cache::ResultCache;
pub use result_header::ResultHeader;
