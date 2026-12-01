//! Noticing records another process wrote to the same data directory.
//! The record files are scanned on a timer; a file that is new, has a
//! different version than this process last saw, or is gone is announced
//! on the change feed, exactly as a write through this process is.

use super::entity::read_record;
use crate::memory::LocalFeed;
use gw_core::ports::{Change, EntityKey};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

/// What this process knows of one record file.
#[derive(Clone)]
struct Seen {
    key: EntityKey,
    version: u64,
    modified: Option<SystemTime>,
}

#[derive(Default)]
pub(crate) struct Watch {
    seen: Mutex<HashMap<PathBuf, Seen>>,
}

fn record_files(dir: &Path, found: &mut Vec<(PathBuf, Option<SystemTime>)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            record_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "json") {
            found.push((path, meta.modified().ok()));
        }
    }
}

impl Watch {
    /// This process wrote `version` of `key` to `path`.
    pub fn wrote(&self, path: &Path, key: &EntityKey, version: u64) {
        let seen = Seen {
            key: key.clone(),
            version,
            modified: None,
        };
        self.seen.lock().unwrap().insert(path.to_path_buf(), seen);
    }

    /// This process deleted the record at `path`.
    pub fn removed(&self, path: &Path) {
        self.seen.lock().unwrap().remove(path);
    }

    fn unchanged(&self, path: &Path, modified: Option<SystemTime>) -> bool {
        let seen = self.seen.lock().unwrap();
        let known = seen.get(path).and_then(|s| s.modified);
        known.is_some() && known == modified
    }

    /// Scan `root/entities` once. Changes found are sent to `feed`
    /// unless `quiet` (the first scan only learns what is there).
    pub async fn scan(&self, root: &Path, feed: &LocalFeed, quiet: bool) {
        let dir = root.join("entities");
        let listed = tokio::task::spawn_blocking(move || {
            let mut found = Vec::new();
            record_files(&dir, &mut found);
            found
        });
        let Ok(files) = listed.await else {
            return;
        };
        for (path, modified) in &files {
            if self.unchanged(path, *modified) {
                continue;
            }
            let Ok(Some(record)) = read_record(path).await else {
                continue;
            };
            let seen = Seen {
                key: record.key.clone(),
                version: record.version,
                modified: *modified,
            };
            let before = self.seen.lock().unwrap().insert(path.clone(), seen);
            if !quiet && before.is_none_or(|b| b.version != record.version) {
                feed.publish(Change::Put {
                    key: record.key,
                    version: record.version,
                });
            }
        }
        self.gone(&files, feed, quiet);
    }

    /// Announce the records whose files are no longer there.
    fn gone(&self, files: &[(PathBuf, Option<SystemTime>)], feed: &LocalFeed, quiet: bool) {
        let mut seen = self.seen.lock().unwrap();
        let present: std::collections::HashSet<&PathBuf> = files.iter().map(|(p, _)| p).collect();
        let missing: Vec<PathBuf> = seen
            .keys()
            .filter(|p| !present.contains(p))
            .cloned()
            .collect();
        for path in missing {
            // A file written after the listing was taken is not in it.
            if path.exists() {
                continue;
            }
            let Some(entry) = seen.get(&path) else {
                continue;
            };
            if !quiet {
                feed.publish(Change::Delete {
                    key: entry.key.clone(),
                });
            }
            seen.remove(&path);
        }
    }
}
