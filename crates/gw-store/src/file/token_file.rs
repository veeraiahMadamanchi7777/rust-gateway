//! The on-disk form of one token record and where it lives.

use super::paths::segment;
use gw_core::ports::{StoreError, StoreResult, TokenEntry, TokenKind};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TokenFile {
    /// Epoch milliseconds at which the record is purged; none: never.
    pub purge_at: Option<u64>,
    pub app_id: String,
    pub end_user: String,
    pub body: String,
}

impl TokenFile {
    pub fn new(entry: TokenEntry, until: Option<SystemTime>) -> StoreResult<Self> {
        let body = String::from_utf8(entry.body)
            .map_err(|_| StoreError::Invalid("a token record must be UTF-8".into()))?;
        Ok(TokenFile {
            purge_at: until.map(millis),
            app_id: entry.app_id,
            end_user: entry.end_user,
            body,
        })
    }

    pub fn until(&self) -> Option<SystemTime> {
        self.purge_at
            .map(|ms| UNIX_EPOCH + Duration::from_millis(ms))
    }

    pub fn entry(&self) -> TokenEntry {
        TokenEntry {
            body: self.body.clone().into_bytes(),
            app_id: self.app_id.clone(),
            end_user: self.end_user.clone(),
            expires: None,
        }
    }

    pub fn parse(bytes: &[u8]) -> Option<Self> {
        serde_json::from_slice(bytes).ok()
    }
}

fn millis(time: SystemTime) -> u64 {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    since.as_millis().min(u64::MAX as u128) as u64
}

/// `<data dir>/tokens/<org>`: every token record of one organization.
pub(crate) fn org_dir(root: &Path, org: &str) -> StoreResult<PathBuf> {
    Ok(root.join("tokens").join(segment(org)?))
}

pub(crate) fn kind_dir(root: &Path, org: &str, kind: TokenKind) -> StoreResult<PathBuf> {
    Ok(org_dir(root, org)?.join(kind.as_str()))
}

pub(crate) fn token_path(
    root: &Path,
    org: &str,
    kind: TokenKind,
    name: &str,
) -> StoreResult<PathBuf> {
    Ok(kind_dir(root, org, kind)?.join(format!("{}.json", segment(name)?)))
}
