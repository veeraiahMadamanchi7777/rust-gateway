//! `<CacheLookupTimeoutInSeconds>`: a lookup that takes longer counts as
//! a cache miss, as does one the store fails.

use gw_core::ports::CacheStore;
use gw_core::ConfigError;
use gw_kit::ElementReader;
use std::time::Duration;

#[derive(Debug, Clone, Copy)]
pub struct LookupTimeout(Duration);

impl LookupTimeout {
    /// `default_seconds` is the policy's documented default.
    pub fn read(reader: &ElementReader, default_seconds: u64) -> Result<Self, ConfigError> {
        let seconds = match reader.integer("CacheLookupTimeoutInSeconds")? {
            None => default_seconds,
            Some(seconds) if seconds < 0 => {
                let problem = "must not be negative (InvalidTimeout)";
                return Err(reader.error("CacheLookupTimeoutInSeconds", problem));
            }
            Some(seconds) => seconds as u64,
        };
        Ok(LookupTimeout(Duration::from_secs(seconds)))
    }

    pub async fn get(&self, cache: &dyn CacheStore, key: &str) -> Option<Vec<u8>> {
        let found = tokio::time::timeout(self.0, cache.get(key)).await;
        found.ok()?.ok().flatten()
    }
}
