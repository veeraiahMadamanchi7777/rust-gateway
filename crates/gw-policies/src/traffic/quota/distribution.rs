//! `<Distributed>`, `<Synchronous>` and `<AsynchronousConfiguration>`:
//! where a quota's counter lives and when a node reports to it.

use gw_core::ConfigError;
use gw_kit::ElementReader;
use std::time::Duration;

/// Apigee's default interval between asynchronous updates, and the
/// shortest it allows ("The sync interval must be >= 10 seconds"); a
/// shorter one is used as 10 (@assumed: only a negative one is refused).
const DEFAULT_SYNC: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Distribution {
    /// Not distributed: each gateway instance keeps its own count.
    Local,
    /// One central count, updated on every request.
    Synchronous,
    /// One central count; a node counts locally and reports every
    /// `interval`, or sooner after `messages` requests.
    Asynchronous {
        interval: Duration,
        messages: Option<u64>,
    },
}

fn whole(reader: &ElementReader, child: &str, error: &str) -> Result<Option<u64>, ConfigError> {
    match reader.integer(child)? {
        Some(value) if value < 0 => {
            Err(reader.error(child, &format!("must not be negative ({error})")))
        }
        value => Ok(value.map(|v| v as u64)),
    }
}

pub fn read(reader: &ElementReader) -> Result<Distribution, ConfigError> {
    let distributed = reader.bool("Distributed", false)?;
    let synchronous = reader.bool("Synchronous", false)?;
    let config = reader.child("AsynchronousConfiguration");
    let (mut interval, mut messages) = (DEFAULT_SYNC, None);
    if let Some(config) = &config {
        if synchronous {
            let problem = "cannot be combined with <Synchronous>true</Synchronous> \
                           (InvalidAsynchronizeConfigurationForSynchronousQuota)";
            return Err(reader.error("AsynchronousConfiguration", problem));
        }
        let error = "InvalidSynchronizeIntervalForAsyncConfiguration";
        if let Some(seconds) = whole(config, "SyncIntervalInSeconds", error)? {
            interval = Duration::from_secs(seconds).max(DEFAULT_SYNC);
        }
        messages = whole(config, "SyncMessageCount", "SyncMessageCount")?.filter(|m| *m > 0);
    }
    Ok(match (distributed, synchronous) {
        (false, _) => Distribution::Local,
        (true, true) => Distribution::Synchronous,
        (true, false) => Distribution::Asynchronous { interval, messages },
    })
}
