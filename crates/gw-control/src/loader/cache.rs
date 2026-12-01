//! Parsed bundles kept by revision, so a change to one record does not
//! unzip and parse every deployed bundle again. An entry is used only
//! while the revision record it was parsed from is unchanged.

use crate::records::BundleType;
use gw_bundle::BundleContent;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

type Key = (BundleType, String, String);

struct Entry {
    /// The revision record's store version and creation time: a
    /// revision deleted and imported again has the same number.
    stamp: (u64, String),
    content: BundleContent,
}

#[derive(Default)]
pub(crate) struct BundleCache {
    entries: Mutex<HashMap<Key, Entry>>,
    parsed: AtomicU64,
}

fn key(kind: BundleType, name: &str, revision: &str) -> Key {
    (kind, name.to_string(), revision.to_string())
}

impl BundleCache {
    pub fn get(
        &self,
        kind: BundleType,
        name: &str,
        rev: &str,
        stamp: &(u64, String),
    ) -> Option<BundleContent> {
        let entries = self.entries.lock().unwrap();
        let entry = entries.get(&key(kind, name, rev))?;
        (&entry.stamp == stamp).then(|| entry.content.clone())
    }

    pub fn put(
        &self,
        kind: BundleType,
        name: &str,
        rev: &str,
        stamp: (u64, String),
        content: &BundleContent,
    ) {
        self.parsed.fetch_add(1, Ordering::Relaxed);
        let entry = Entry {
            stamp,
            content: content.clone(),
        };
        let mut entries = self.entries.lock().unwrap();
        entries.insert(key(kind, name, rev), entry);
    }

    /// Forget every revision of `name` except `keep`.
    pub fn keep_only(&self, kind: BundleType, name: &str, keep: Option<&str>) {
        let mut entries = self.entries.lock().unwrap();
        entries.retain(|(k, n, rev), _| *k != kind || n != name || Some(rev.as_str()) == keep);
    }

    /// How many bundle archives were unzipped and parsed so far.
    pub fn parsed(&self) -> u64 {
        self.parsed.load(Ordering::Relaxed)
    }
}
