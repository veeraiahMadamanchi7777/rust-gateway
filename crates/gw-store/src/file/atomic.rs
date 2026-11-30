use super::io_error;
use gw_core::ports::StoreResult;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::io::AsyncWriteExt;

/// A sibling of `path` that no other write is using. The leading dot
/// keeps it apart from stored names, which never start with one.
fn temp_path(path: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    path.with_file_name(format!(".tmp-{}-{n}", std::process::id()))
}

async fn write_synced(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = tokio::fs::File::create(path).await?;
    file.write_all(bytes).await?;
    file.sync_all().await
}

/// Replaces `path` with `bytes` in one step: readers see the old content
/// or the new, never a partial file, even if the process dies mid-write.
pub(crate) async fn write(path: &Path, bytes: &[u8]) -> StoreResult<()> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| io_error("create", parent, e))?;
    }
    let temp = temp_path(path);
    let written = match write_synced(&temp, bytes).await {
        Ok(()) => tokio::fs::rename(&temp, path).await,
        Err(error) => Err(error),
    };
    if let Err(error) = written {
        let _ = tokio::fs::remove_file(&temp).await;
        return Err(io_error("write", path, error));
    }
    Ok(())
}

/// The file's content, or `None` when there is no such file.
pub(crate) async fn read(path: &Path) -> StoreResult<Option<Vec<u8>>> {
    match tokio::fs::read(path).await {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error("read", path, error)),
    }
}

/// Returns false when there was no such file.
pub(crate) async fn remove(path: &Path) -> StoreResult<bool> {
    match tokio::fs::remove_file(path).await {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(io_error("delete", path, error)),
    }
}
