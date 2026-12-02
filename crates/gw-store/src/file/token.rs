use super::token_file::{kind_dir, org_dir, token_path, TokenFile};
use super::{atomic, io_error};
use crate::token_purge::{alive, purge_at};
use async_trait::async_trait;
use gw_core::ports::{Clock, StoreResult, TokenEntry, TokenFilter, TokenKind, TokenStore};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

/// How often a put also sweeps the organization's purged records.
const SWEEP_EVERY: Duration = Duration::from_secs(3600);

/// One JSON file per token under `<data dir>/tokens/<org>/<kind>`, with
/// its purge time. A purged file is removed when it is read, and a put
/// sweeps the organization's purged files at most once an hour (by the
/// `Clock` port). Nothing here is announced on the change feed.
pub struct FileTokenStore {
    root: PathBuf,
    clock: Arc<dyn Clock>,
    purge: Duration,
    next_sweep: Mutex<Option<SystemTime>>,
}

impl FileTokenStore {
    /// Records are purged `purge` after their token expires.
    pub fn new(data_dir: impl AsRef<Path>, clock: Arc<dyn Clock>, purge: Duration) -> Self {
        FileTokenStore {
            root: data_dir.as_ref().to_path_buf(),
            clock,
            purge,
            next_sweep: Mutex::new(None),
        }
    }

    /// The record at `path`, unless it is gone or purged (then removed).
    async fn read(&self, path: &Path) -> StoreResult<Option<TokenFile>> {
        let Some(bytes) = atomic::read(path).await? else {
            return Ok(None);
        };
        let Some(file) = TokenFile::parse(&bytes) else {
            return Ok(None);
        };
        if alive(file.until(), self.clock.now()) {
            return Ok(Some(file));
        }
        atomic::remove(path).await?;
        Ok(None)
    }

    /// The live records in `dir`; purged ones are removed on the way.
    async fn read_dir(&self, dir: &Path) -> StoreResult<Vec<TokenFile>> {
        let mut entries = match tokio::fs::read_dir(dir).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(io_error("list", dir, error)),
        };
        let mut found = Vec::new();
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|e| io_error("list", dir, e))?
        {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "json") {
                found.extend(self.read(&path).await?);
            }
        }
        Ok(found)
    }

    /// Whether this put is the one to sweep, at most once per interval.
    fn sweep_due(&self) -> bool {
        let now = self.clock.now();
        let mut next = self.next_sweep.lock().unwrap_or_else(|e| e.into_inner());
        let due = next.is_none_or(|at| now >= at);
        if due {
            *next = Some(now + SWEEP_EVERY);
        }
        due
    }

    async fn sweep(&self, org: &str) -> StoreResult<()> {
        let org = org_dir(&self.root, org)?;
        for kind in [TokenKind::Access, TokenKind::Refresh, TokenKind::Code] {
            self.read_dir(&org.join(kind.as_str())).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl TokenStore for FileTokenStore {
    async fn put(
        &self,
        org: &str,
        kind: TokenKind,
        name: &str,
        entry: TokenEntry,
    ) -> StoreResult<()> {
        let path = token_path(&self.root, org, kind, name)?;
        let until = purge_at(&entry, self.purge);
        let file = TokenFile::new(entry, until)?;
        let bytes = serde_json::to_vec(&file).expect("a token file serializes");
        atomic::write(&path, &bytes).await?;
        if self.sweep_due() {
            self.sweep(org).await?;
        }
        Ok(())
    }

    async fn get(&self, org: &str, kind: TokenKind, name: &str) -> StoreResult<Option<Vec<u8>>> {
        let path = token_path(&self.root, org, kind, name)?;
        Ok(self.read(&path).await?.map(|file| file.body.into_bytes()))
    }

    async fn delete(&self, org: &str, kind: TokenKind, name: &str) -> StoreResult<bool> {
        let path = token_path(&self.root, org, kind, name)?;
        let live = self.read(&path).await?.is_some();
        Ok(atomic::remove(&path).await? && live)
    }

    async fn list(
        &self,
        org: &str,
        kind: TokenKind,
        filter: TokenFilter<'_>,
    ) -> StoreResult<Vec<Vec<u8>>> {
        let files = self.read_dir(&kind_dir(&self.root, org, kind)?).await?;
        let chosen = files
            .into_iter()
            .filter(|file| filter.matches(&file.entry()));
        Ok(chosen.map(|file| file.body.into_bytes()).collect())
    }
}
