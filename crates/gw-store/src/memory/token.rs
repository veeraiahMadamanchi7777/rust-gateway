use crate::token_purge::{alive, map_key, purge_at};
use async_trait::async_trait;
use gw_core::ports::{Clock, StoreResult, TokenEntry, TokenFilter, TokenKind, TokenStore};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

/// A stored token and the time it is purged.
struct Held {
    org: String,
    kind: TokenKind,
    entry: TokenEntry,
    until: Option<SystemTime>,
}

#[derive(Default)]
struct Tokens {
    held: HashMap<String, Held>,
    sweep_at: usize,
}

const FIRST_SWEEP: usize = 1024;

/// OAuth tokens in a map, purged by the `Clock` port: a record that is
/// past its purge time is never returned, and purged ones are swept out
/// as the map grows.
pub struct MemoryTokenStore {
    tokens: Mutex<Tokens>,
    clock: Arc<dyn Clock>,
    purge: Duration,
}

impl MemoryTokenStore {
    /// Records are purged `purge` after their token expires.
    pub fn new(clock: Arc<dyn Clock>, purge: Duration) -> Self {
        MemoryTokenStore {
            tokens: Mutex::new(Tokens {
                held: HashMap::new(),
                sweep_at: FIRST_SWEEP,
            }),
            clock,
            purge,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Tokens> {
        self.tokens.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[async_trait]
impl TokenStore for MemoryTokenStore {
    async fn put(
        &self,
        org: &str,
        kind: TokenKind,
        name: &str,
        entry: TokenEntry,
    ) -> StoreResult<()> {
        let now = self.clock.now();
        let until = purge_at(&entry, self.purge);
        let mut tokens = self.lock();
        if tokens.held.len() >= tokens.sweep_at {
            tokens.held.retain(|_, held| alive(held.until, now));
            tokens.sweep_at = (tokens.held.len() * 2).max(FIRST_SWEEP);
        }
        let held = Held {
            org: org.to_string(),
            kind,
            entry,
            until,
        };
        tokens.held.insert(map_key(org, kind, name), held);
        Ok(())
    }

    async fn get(&self, org: &str, kind: TokenKind, name: &str) -> StoreResult<Option<Vec<u8>>> {
        let now = self.clock.now();
        let tokens = self.lock();
        let held = tokens.held.get(&map_key(org, kind, name));
        let live = held.filter(|held| alive(held.until, now));
        Ok(live.map(|held| held.entry.body.clone()))
    }

    async fn delete(&self, org: &str, kind: TokenKind, name: &str) -> StoreResult<bool> {
        let now = self.clock.now();
        let removed = self.lock().held.remove(&map_key(org, kind, name));
        Ok(removed.is_some_and(|held| alive(held.until, now)))
    }

    async fn list(
        &self,
        org: &str,
        kind: TokenKind,
        filter: TokenFilter<'_>,
    ) -> StoreResult<Vec<Vec<u8>>> {
        let now = self.clock.now();
        let tokens = self.lock();
        let wanted = |held: &&Held| {
            held.org == org
                && held.kind == kind
                && alive(held.until, now)
                && filter.matches(&held.entry)
        };
        Ok(tokens
            .held
            .values()
            .filter(wanted)
            .map(|h| h.entry.body.clone())
            .collect())
    }
}
