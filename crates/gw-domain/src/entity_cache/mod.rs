//! The read cache of consumer records: API key index, app, developer and
//! API product, the four records VerifyAPIKey and OAuthV2's
//! VerifyAccessToken read on every call. One cache per instance, in
//! process memory (a cache in Redis would cost the round trip it saves).
//!
//! Correctness rules:
//!
//! - A record is only served from the cache through
//!   [`EntityStore::get_within`](gw_core::ports::EntityStore::get_within),
//!   and only when it was read no more than the caller's `max_age` ago,
//!   itself capped by the cache's own `limit`.
//! - Every write and delete through [`CachedEntities`] drops the record
//!   before the call returns, so the instance that made a change never
//!   serves the old record again.
//! - A change made by another instance drops the record when the change
//!   feed delivers it ([`EntityCache::invalidate`], called by the
//!   gateway's feed follower); a feed resync empties the cache.
//! - A read that started before an invalidation is not stored: every
//!   invalidation moves an epoch forward, and a read is stored only if
//!   the epoch has not moved since the read began.
//!
//! The cache holds missing records too (a key that does not exist), so
//! the number of entries is bounded ([`CAPACITY`]); when full, expired
//! entries are dropped and, if that is not enough, nothing new is kept.

mod store;

pub use store::CachedEntities;

use gw_core::ports::{Clock, EntityKey, EntityKind, Record};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

/// The most entries kept at once.
pub const CAPACITY: usize = 100_000;

/// The record kinds the cache keeps.
pub fn is_cached(kind: EntityKind) -> bool {
    matches!(
        kind,
        EntityKind::Credential | EntityKind::App | EntityKind::Developer | EntityKind::ApiProduct
    )
}

struct Entry {
    record: Option<Record>,
    read_at: SystemTime,
}

#[derive(Default)]
struct State {
    entries: HashMap<EntityKey, Entry>,
    epoch: u64,
}

pub struct EntityCache {
    state: Mutex<State>,
    clock: Arc<dyn Clock>,
    limit: Duration,
}

impl EntityCache {
    /// A cache whose entries are never used once older than `limit`
    /// (zero: nothing is cached).
    pub fn new(clock: Arc<dyn Clock>, limit: Duration) -> Self {
        EntityCache {
            state: Mutex::default(),
            clock,
            limit,
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// How old an entry read at `read_at` is; a clock that went back
    /// makes it too old to use.
    fn age(&self, read_at: SystemTime) -> Duration {
        let now = self.clock.now();
        now.duration_since(read_at).unwrap_or(Duration::MAX)
    }

    /// The cached record (`Some(None)`: cached as missing), if it was
    /// read no more than `max_age` ago.
    pub fn lookup(&self, key: &EntityKey, max_age: Duration) -> Option<Option<Record>> {
        let max_age = max_age.min(self.limit);
        let state = self.state();
        let entry = state.entries.get(key)?;
        (self.age(entry.read_at) < max_age).then(|| entry.record.clone())
    }

    /// The epoch to hand to [`store`](Self::store) for a read about to start.
    pub fn epoch(&self) -> u64 {
        self.state().epoch
    }

    /// Keep what a read returned, unless something was invalidated
    /// since the read began (at `epoch`).
    pub fn store(&self, key: &EntityKey, record: Option<Record>, epoch: u64) {
        if self.limit.is_zero() {
            return;
        }
        let read_at = self.clock.now();
        let mut state = self.state();
        if state.epoch != epoch || !self.room(&mut state) {
            return;
        }
        state.entries.insert(key.clone(), Entry { record, read_at });
    }

    fn room(&self, state: &mut State) -> bool {
        if state.entries.len() < CAPACITY {
            return true;
        }
        state
            .entries
            .retain(|_, e| self.age(e.read_at) < self.limit);
        state.entries.len() < CAPACITY
    }

    /// Forget one record.
    pub fn invalidate(&self, key: &EntityKey) {
        let mut state = self.state();
        state.epoch += 1;
        state.entries.remove(key);
    }

    /// Forget everything (the change feed may have lost changes).
    pub fn clear(&self) {
        let mut state = self.state();
        state.epoch += 1;
        state.entries.clear();
    }

    /// How many entries are held.
    pub fn len(&self) -> usize {
        self.state().entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
