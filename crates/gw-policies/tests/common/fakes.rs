use async_trait::async_trait;
use gw_core::ports::*;
use gw_core::{Fault, Message, MessageContext};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Starts at 2024-01-01T00:00:00Z and moves only when a test says so.
pub struct FakeClock(Mutex<SystemTime>);

pub const START_SECS: u64 = 1_704_067_200;

impl Default for FakeClock {
    fn default() -> Self {
        FakeClock(Mutex::new(UNIX_EPOCH + Duration::from_secs(START_SECS)))
    }
}

impl FakeClock {
    pub fn advance(&self, by: Duration) {
        *self.0.lock().unwrap() += by;
    }
}

impl Clock for FakeClock {
    fn now(&self) -> SystemTime {
        *self.0.lock().unwrap()
    }
}

/// Values that expire by the fake clock.
struct Expiring<T> {
    clock: Arc<FakeClock>,
    items: Mutex<HashMap<String, (T, SystemTime)>>,
}

impl<T: Clone> Expiring<T> {
    fn new(clock: Arc<FakeClock>) -> Self {
        Expiring {
            clock,
            items: Mutex::new(HashMap::new()),
        }
    }

    fn live(&self, key: &str) -> Option<T> {
        let mut items = self.items.lock().unwrap();
        let now = self.clock.now();
        items.retain(|_, (_, until)| *until > now);
        items.get(key).map(|(v, _)| v.clone())
    }
}

pub struct MemCounters(Expiring<u64>);

impl MemCounters {
    pub fn new(clock: Arc<FakeClock>) -> Self {
        MemCounters(Expiring::new(clock))
    }
}

#[async_trait]
impl CounterStore for MemCounters {
    async fn increment(&self, key: &str, by: u64, window: Duration) -> StoreResult<u64> {
        let current = self.0.live(key);
        let mut items = self.0.items.lock().unwrap();
        let until = self.0.clock.now() + window;
        let entry = items.entry(key.to_string()).or_insert((0, until));
        entry.0 = current.unwrap_or(0) + by;
        Ok(entry.0)
    }

    async fn get(&self, key: &str) -> StoreResult<u64> {
        Ok(self.0.live(key).unwrap_or(0))
    }

    async fn reset(&self, key: &str) -> StoreResult<()> {
        self.0.items.lock().unwrap().remove(key);
        Ok(())
    }
}

pub struct MemCache(Expiring<Vec<u8>>);

impl MemCache {
    pub fn new(clock: Arc<FakeClock>) -> Self {
        MemCache(Expiring::new(clock))
    }
}

#[async_trait]
impl CacheStore for MemCache {
    async fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>> {
        Ok(self.0.live(key))
    }

    async fn put(&self, key: &str, value: Vec<u8>, ttl: Duration) -> StoreResult<()> {
        let until = self.0.clock.now() + ttl;
        let mut items = self.0.items.lock().unwrap();
        items.insert(key.to_string(), (value, until));
        Ok(())
    }

    async fn remove(&self, key: &str) -> StoreResult<()> {
        self.0.items.lock().unwrap().remove(key);
        Ok(())
    }

    async fn remove_prefix(&self, prefix: &str) -> StoreResult<()> {
        let mut items = self.0.items.lock().unwrap();
        items.retain(|k, _| !k.starts_with(prefix));
        Ok(())
    }
}

#[derive(Default)]
pub struct MemEntities(Mutex<HashMap<String, Record>>);

#[async_trait]
impl EntityStore for MemEntities {
    async fn get(&self, key: &EntityKey) -> StoreResult<Option<Record>> {
        Ok(self.0.lock().unwrap().get(&key.path()).cloned())
    }

    async fn list(&self, org: &str, scope: &Scope, kind: EntityKind) -> StoreResult<Vec<Record>> {
        let all = self.0.lock().unwrap();
        let wanted = |r: &&Record| r.key.org == org && &r.key.scope == scope && r.key.kind == kind;
        Ok(all.values().filter(wanted).cloned().collect())
    }

    async fn put(
        &self,
        key: &EntityKey,
        body: serde_json::Value,
        _expected: Expected,
    ) -> StoreResult<u64> {
        let mut all = self.0.lock().unwrap();
        let version = all.get(&key.path()).map_or(1, |r| r.version + 1);
        let record = Record {
            key: key.clone(),
            version,
            body,
        };
        all.insert(key.path(), record);
        Ok(version)
    }

    async fn delete(&self, key: &EntityKey) -> StoreResult<bool> {
        Ok(self.0.lock().unwrap().remove(&key.path()).is_some())
    }
}

pub struct NoHttp;

#[async_trait]
impl HttpClient for NoHttp {
    async fn send(&self, _request: OutboundRequest) -> Result<Message, HttpError> {
        Err(HttpError::Connect("no network in tests".into()))
    }
}

pub struct NoFlows;

#[async_trait]
impl FlowInvoker for NoFlows {
    async fn invoke(&self, _flow: &str, _ctx: &mut MessageContext) -> Result<(), Fault> {
        Ok(())
    }
}
