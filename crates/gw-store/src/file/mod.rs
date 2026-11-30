//! File adapters for a single instance: records and blobs under one data
//! directory. Version checks are atomic within this process only, so two
//! processes must not write to the same directory.

mod atomic;
mod blob;
mod entity;
mod paths;

pub use blob::FileBlobStore;
pub use entity::FileEntityStore;

use gw_core::ports::StoreError;

pub(crate) fn io_error(action: &str, path: &std::path::Path, error: std::io::Error) -> StoreError {
    StoreError::Unavailable(format!("{action} {}: {error}", path.display()))
}
