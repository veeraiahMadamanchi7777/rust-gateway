use super::{atomic, io_error, paths};
use crate::expected;
use crate::memory::LocalFeed;
use async_trait::async_trait;
use gw_core::ports::{
    Change, EntityKey, EntityKind, EntityStore, Expected, Record, Scope, StoreError, StoreResult,
};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use tokio::sync::Mutex;

/// One JSON file per record under `<data dir>/entities`, at the record's
/// `EntityKey::path()`. Writers take turns, which makes the version check
/// and the write one step; readers never wait.
pub struct FileEntityStore {
    root: PathBuf,
    feed: LocalFeed,
    writing: Mutex<()>,
}

impl FileEntityStore {
    pub fn new(data_dir: impl AsRef<Path>, feed: LocalFeed) -> Self {
        FileEntityStore {
            root: data_dir.as_ref().to_path_buf(),
            feed,
            writing: Mutex::new(()),
        }
    }
}

async fn read_record(path: &Path) -> StoreResult<Option<Record>> {
    let Some(bytes) = atomic::read(path).await? else {
        return Ok(None);
    };
    let record = serde_json::from_slice(&bytes)
        .map_err(|e| StoreError::Invalid(format!("{}: {e}", path.display())))?;
    Ok(Some(record))
}

fn is_record_file(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "json")
}

#[async_trait]
impl EntityStore for FileEntityStore {
    async fn get(&self, key: &EntityKey) -> StoreResult<Option<Record>> {
        read_record(&paths::entity_file(&self.root, key)?).await
    }

    async fn list(&self, org: &str, scope: &Scope, kind: EntityKind) -> StoreResult<Vec<Record>> {
        let dir = paths::entity_dir(&self.root, org, scope, kind)?;
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(io_error("list", &dir, error)),
        };
        let mut found = Vec::new();
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|e| io_error("list", &dir, e))?
        {
            let path = entry.path();
            if !is_record_file(&path) {
                continue;
            }
            // A record deleted since the directory was read is skipped.
            found.extend(read_record(&path).await?);
        }
        found.sort_by(|a: &Record, b| a.key.name.cmp(&b.key.name));
        Ok(found)
    }

    async fn put(
        &self,
        key: &EntityKey,
        body: serde_json::Value,
        expected: Expected,
    ) -> StoreResult<u64> {
        let path = paths::entity_file(&self.root, key)?;
        let _turn = self.writing.lock().await;
        let found = read_record(&path).await?.map(|record| record.version);
        expected::check(key, expected, found)?;
        let version = found.unwrap_or(0) + 1;
        let record = Record {
            key: key.clone(),
            version,
            body,
        };
        let bytes =
            serde_json::to_vec_pretty(&record).map_err(|e| StoreError::Invalid(e.to_string()))?;
        atomic::write(&path, &bytes).await?;
        self.feed.publish(Change::Put {
            key: key.clone(),
            version,
        });
        Ok(version)
    }

    async fn delete(&self, key: &EntityKey) -> StoreResult<bool> {
        let path = paths::entity_file(&self.root, key)?;
        let _turn = self.writing.lock().await;
        let existed = atomic::remove(&path).await?;
        if existed {
            self.feed.publish(Change::Delete { key: key.clone() });
        }
        Ok(existed)
    }
}
