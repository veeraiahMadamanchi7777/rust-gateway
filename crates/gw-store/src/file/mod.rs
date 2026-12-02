//! File adapters: records and blobs under one data directory. Several
//! processes may share the directory: a lock file makes each version
//! check and its write one step across them (`lock.rs`), and each
//! process polls the directory for records the others wrote and
//! announces them on its change feed (`watch.rs`). The directory must be
//! on a file system with working advisory locks (not every network file
//! system has them); counters and caches stay per process. OAuth tokens
//! are files too, under `<data dir>/tokens` (`token.rs`).

mod atomic;
mod blob;
mod entity;
mod lock;
mod paths;
mod token;
mod token_file;
mod watch;

pub use blob::FileBlobStore;
pub use entity::FileEntityStore;
pub use token::FileTokenStore;

use gw_core::ports::StoreError;

pub(crate) fn io_error(action: &str, path: &std::path::Path, error: std::io::Error) -> StoreError {
    StoreError::Unavailable(format!("{action} {}: {error}", path.display()))
}
