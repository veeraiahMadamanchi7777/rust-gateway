//! When a token record stops existing: a delay after the token expires.

use gw_core::ports::{TokenEntry, TokenKind};
use std::time::{Duration, SystemTime};

/// Apigee purges a token three days after it expires
/// (`api-platform/security/oauth/oauth-introduction`).
pub const DEFAULT_TOKEN_PURGE: Duration = Duration::from_secs(3 * 24 * 3600);

/// The time `entry` is purged; `None` when it never expires.
pub(crate) fn purge_at(entry: &TokenEntry, delay: Duration) -> Option<SystemTime> {
    entry.expires.map(|expires| expires + delay)
}

/// Whether a record purged at `until` is still there at `now`.
pub(crate) fn alive(until: Option<SystemTime>, now: SystemTime) -> bool {
    until.is_none_or(|until| now < until)
}

/// One key for an org, kind and name, for the maps of the memory adapter.
pub(crate) fn map_key(org: &str, kind: TokenKind, name: &str) -> String {
    format!("{org}\u{0}{}\u{0}{name}", kind.as_str())
}
