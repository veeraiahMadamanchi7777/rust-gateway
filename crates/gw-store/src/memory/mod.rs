//! In-memory adapters. State is per process and lost on exit.

mod blob;
mod cache;
mod counter;
mod entity;
mod expiring;
mod feed;
mod token;
mod window_log;

pub use blob::MemoryBlobStore;
pub use cache::MemoryCacheStore;
pub use counter::MemoryCounterStore;
pub use entity::MemoryEntityStore;
pub use feed::LocalFeed;
pub use token::MemoryTokenStore;
