use crate::memory::LocalFeed;
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Where records, bundle archives and the change feed live.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordsBackend {
    /// Lost on exit; for tests and trials.
    #[default]
    Memory,
    /// JSON files under `data_dir`; for a single instance.
    File,
    /// Shared by several instances.
    Redis,
}

/// Where counters and cache entries live.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HotBackend {
    /// Per instance.
    #[default]
    Memory,
    /// Global across instances.
    Redis,
}

/// Which adapter backs each storage port. Read from the gateway's
/// configuration file, or built in code with the constructors below.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct StoreConfig {
    pub records: RecordsBackend,
    pub hot: HotBackend,
    /// Used when `records` is `file`.
    pub data_dir: PathBuf,
    /// Required when either backend is `redis`.
    pub redis_url: Option<String>,
    /// Prepended to every Redis key and channel name.
    pub redis_key_prefix: String,
    /// Changes a feed subscriber may leave unread before it is sent
    /// `Change::Resync` instead of the changes it missed.
    pub feed_capacity: usize,
    /// With `records: file`: how often, in milliseconds, the data
    /// directory is checked for records another process wrote. 0 turns
    /// the check off (one process owns the directory).
    pub file_poll_ms: u64,
    /// How long, in seconds, an expired OAuth token is kept (and still
    /// reported as expired) before it is purged. Apigee's default is
    /// three days.
    pub token_purge_seconds: u64,
}

impl Default for StoreConfig {
    fn default() -> Self {
        StoreConfig {
            records: RecordsBackend::Memory,
            hot: HotBackend::Memory,
            data_dir: PathBuf::from("data"),
            redis_url: None,
            redis_key_prefix: "gw".to_string(),
            feed_capacity: LocalFeed::DEFAULT_CAPACITY,
            file_poll_ms: 1000,
            token_purge_seconds: crate::DEFAULT_TOKEN_PURGE.as_secs(),
        }
    }
}

impl StoreConfig {
    pub fn memory() -> Self {
        StoreConfig::default()
    }

    /// Records and blobs in files under `data_dir`; counters and cache in memory.
    pub fn file(data_dir: impl AsRef<Path>) -> Self {
        StoreConfig {
            records: RecordsBackend::File,
            data_dir: data_dir.as_ref().to_path_buf(),
            ..StoreConfig::default()
        }
    }

    /// Everything in Redis.
    pub fn redis(url: &str) -> Self {
        StoreConfig {
            records: RecordsBackend::Redis,
            hot: HotBackend::Redis,
            redis_url: Some(url.to_string()),
            ..StoreConfig::default()
        }
    }

    pub fn with_hot(mut self, hot: HotBackend) -> Self {
        self.hot = hot;
        self
    }

    pub fn with_redis_url(mut self, url: &str) -> Self {
        self.redis_url = Some(url.to_string());
        self
    }

    pub fn with_key_prefix(mut self, prefix: &str) -> Self {
        self.redis_key_prefix = prefix.to_string();
        self
    }

    pub fn with_feed_capacity(mut self, capacity: usize) -> Self {
        self.feed_capacity = capacity;
        self
    }
}
