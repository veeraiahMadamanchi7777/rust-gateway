use super::StoreResult;
use async_trait::async_trait;
use std::time::SystemTime;

/// Which OAuth credential a token record is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenKind {
    Access,
    Refresh,
    Code,
}

impl TokenKind {
    pub fn as_str(self) -> &'static str {
        match self {
            TokenKind::Access => "access",
            TokenKind::Refresh => "refresh",
            TokenKind::Code => "code",
        }
    }
}

/// One token record as the store keeps it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenEntry {
    /// The record, as JSON.
    pub body: Vec<u8>,
    /// The app the token was issued to, for [`TokenFilter::App`].
    pub app_id: String,
    /// The app end user, for [`TokenFilter::EndUser`]; may be empty.
    pub end_user: String,
    /// When the token expires (by the `Clock` port); `None` never.
    pub expires: Option<SystemTime>,
}

/// Which tokens of a kind to list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenFilter<'a> {
    App(&'a str),
    EndUser(&'a str),
}

impl TokenFilter<'_> {
    pub fn matches(&self, entry: &TokenEntry) -> bool {
        match self {
            TokenFilter::App(app) => entry.app_id == *app,
            TokenFilter::EndUser(user) => entry.end_user == *user,
        }
    }
}

/// OAuth access tokens, refresh tokens and authorization codes: hot,
/// high-volume and short-lived, so they are kept apart from the records
/// in the [`EntityStore`](super::EntityStore) and not announced on the
/// change feed. A record is purged a configured delay after it expires
/// (Apigee keeps an expired token three days, so that it can still be
/// reported as expired).
#[async_trait]
pub trait TokenStore: Send + Sync {
    /// Stores or replaces the record `name` of `kind`.
    async fn put(
        &self,
        org: &str,
        kind: TokenKind,
        name: &str,
        entry: TokenEntry,
    ) -> StoreResult<()>;

    /// The record's body, unless there is none or it has been purged.
    async fn get(&self, org: &str, kind: TokenKind, name: &str) -> StoreResult<Option<Vec<u8>>>;

    /// Returns false when there was no such record.
    async fn delete(&self, org: &str, kind: TokenKind, name: &str) -> StoreResult<bool>;

    /// The bodies of the records of `kind` that `filter` picks.
    async fn list(
        &self,
        org: &str,
        kind: TokenKind,
        filter: TokenFilter<'_>,
    ) -> StoreResult<Vec<Vec<u8>>>;
}
