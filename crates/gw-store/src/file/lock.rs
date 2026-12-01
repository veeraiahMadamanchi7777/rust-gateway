//! The lock that makes a version check and its write one step across
//! processes: an exclusive advisory lock on `<data dir>/entities/.lock`,
//! held for the length of one put or delete. It is released when the
//! guard is dropped, and by the operating system if the process dies.

use super::io_error;
use gw_core::ports::{StoreError, StoreResult};
use std::fs::File;
use std::path::{Path, PathBuf};

pub(crate) struct DirLock {
    path: PathBuf,
}

/// Holds the lock until dropped.
pub(crate) struct Held(File);

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

fn open_locked(path: &Path) -> std::io::Result<File> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file = File::options().create(true).append(true).open(path)?;
    file.lock()?;
    Ok(file)
}

impl DirLock {
    pub fn new(data_dir: &Path) -> Self {
        DirLock {
            path: data_dir.join("entities").join(".lock"),
        }
    }

    /// Wait for the lock. Waiting happens off the async threads.
    pub async fn hold(&self) -> StoreResult<Held> {
        let path = self.path.clone();
        let opened = tokio::task::spawn_blocking(move || open_locked(&path)).await;
        match opened {
            Ok(Ok(file)) => Ok(Held(file)),
            Ok(Err(error)) => Err(io_error("lock", &self.path, error)),
            Err(error) => Err(StoreError::Unavailable(format!("lock: {error}"))),
        }
    }
}
