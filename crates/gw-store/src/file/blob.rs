use super::{atomic, paths};
use async_trait::async_trait;
use gw_core::ports::{BlobStore, StoreResult};
use std::path::{Path, PathBuf};

/// Blobs as files in `<data dir>/blobs`.
pub struct FileBlobStore {
    root: PathBuf,
}

impl FileBlobStore {
    pub fn new(data_dir: impl AsRef<Path>) -> Self {
        FileBlobStore {
            root: data_dir.as_ref().to_path_buf(),
        }
    }
}

#[async_trait]
impl BlobStore for FileBlobStore {
    async fn put(&self, key: &str, bytes: Vec<u8>) -> StoreResult<()> {
        atomic::write(&paths::blob_file(&self.root, key)?, &bytes).await
    }

    async fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>> {
        atomic::read(&paths::blob_file(&self.root, key)?).await
    }

    async fn delete(&self, key: &str) -> StoreResult<bool> {
        atomic::remove(&paths::blob_file(&self.root, key)?).await
    }
}
