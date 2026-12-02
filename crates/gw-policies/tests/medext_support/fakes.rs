use async_trait::async_trait;
use gw_core::ports::*;
use gw_core::{Fault, Message, MessageContext, Services};
use gw_store::{memory::MemoryTokenStore, DEFAULT_TOKEN_PURGE as PURGE};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

#[derive(Default)]
pub struct MemEntities(pub Mutex<BTreeMap<String, Record>>);

#[async_trait]
impl EntityStore for MemEntities {
    async fn get(&self, key: &EntityKey) -> StoreResult<Option<Record>> {
        Ok(self.0.lock().unwrap().get(&key.path()).cloned())
    }

    async fn list(&self, org: &str, scope: &Scope, kind: EntityKind) -> StoreResult<Vec<Record>> {
        let all = self.0.lock().unwrap();
        let matches = |r: &&Record| r.key.org == org && &r.key.scope == scope && r.key.kind == kind;
        Ok(all.values().filter(matches).cloned().collect())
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

/// Records every outbound request and answers with a scripted result.
pub struct FakeHttp {
    pub sent: Mutex<Vec<OutboundRequest>>,
    pub reply: Mutex<Result<Message, HttpError>>,
    /// Calls to a URL containing one of these cannot connect.
    pub down: Mutex<Vec<String>>,
}

impl Default for FakeHttp {
    fn default() -> Self {
        FakeHttp {
            sent: Mutex::default(),
            reply: Mutex::new(Ok(Message::response(200))),
            down: Mutex::default(),
        }
    }
}

#[async_trait]
impl HttpClient for FakeHttp {
    async fn send(&self, request: OutboundRequest) -> Result<Message, HttpError> {
        let down = self.down.lock().unwrap().clone();
        let refused = down.iter().any(|part| request.url.contains(part));
        self.sent.lock().unwrap().push(request);
        match refused {
            true => Err(HttpError::Connect("connection refused".into())),
            false => self.reply.lock().unwrap().clone(),
        }
    }
}

/// Records shared flow calls with the variables named in `watch`.
#[derive(Default)]
pub struct FakeFlows {
    pub watch: Vec<String>,
    pub calls: Mutex<Vec<(String, Vec<Option<String>>)>>,
    pub fail_with: Option<Fault>,
}

#[async_trait]
impl FlowInvoker for FakeFlows {
    async fn invoke(&self, shared_flow: &str, ctx: &mut MessageContext) -> Result<(), Fault> {
        let seen = self.watch.iter().map(|n| super::var(ctx, n)).collect();
        self.calls.lock().unwrap().push((shared_flow.into(), seen));
        ctx.set("sharedflow.ran", true);
        self.fail_with.clone().map_or(Ok(()), Err)
    }
}

struct Unused;

#[async_trait]
impl CounterStore for Unused {
    async fn increment(&self, _: &str, _: u64, _: Duration) -> StoreResult<u64> {
        Ok(0)
    }
    async fn get(&self, _: &str) -> StoreResult<u64> {
        Ok(0)
    }
    async fn reset(&self, _: &str) -> StoreResult<()> {
        Ok(())
    }
}

/// Keeps entries with the time-to-live they were stored with.
#[derive(Default)]
pub struct MemCache(pub Mutex<BTreeMap<String, (Vec<u8>, Duration)>>);

#[async_trait]
impl CacheStore for MemCache {
    async fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>> {
        Ok(self.0.lock().unwrap().get(key).map(|(v, _)| v.clone()))
    }
    async fn put(&self, key: &str, value: Vec<u8>, ttl: Duration) -> StoreResult<()> {
        self.0.lock().unwrap().insert(key.to_string(), (value, ttl));
        Ok(())
    }
    async fn remove(&self, key: &str) -> StoreResult<()> {
        self.0.lock().unwrap().remove(key);
        Ok(())
    }
    async fn remove_prefix(&self, prefix: &str) -> StoreResult<()> {
        self.0.lock().unwrap().retain(|k, _| !k.starts_with(prefix));
        Ok(())
    }
}

pub struct FixedClock(pub Mutex<SystemTime>);

impl Clock for FixedClock {
    fn now(&self) -> SystemTime {
        *self.0.lock().unwrap()
    }
}

/// The fakes a test keeps hold of to script and inspect them.
pub struct Fakes {
    pub entities: Arc<MemEntities>,
    pub http: Arc<FakeHttp>,
    pub flows: Arc<FakeFlows>,
    pub cache: Arc<MemCache>,
    pub clock: Arc<FixedClock>,
}

impl Default for Fakes {
    fn default() -> Self {
        Fakes {
            entities: Arc::default(),
            http: Arc::default(),
            flows: Arc::default(),
            cache: Arc::default(),
            clock: Arc::new(FixedClock(Mutex::new(SystemTime::UNIX_EPOCH))),
        }
    }
}

impl Fakes {
    /// Store a record body under org `acme`.
    pub fn seed(&self, scope: Scope, kind: EntityKind, name: &str, body: serde_json::Value) {
        let key = EntityKey::new("acme", scope, kind, name);
        let record = Record {
            key: key.clone(),
            version: 1,
            body,
        };
        self.entities.0.lock().unwrap().insert(key.path(), record);
    }

    /// The body of a stored record.
    pub fn stored(&self, scope: Scope, kind: EntityKind, name: &str) -> Option<serde_json::Value> {
        let key = EntityKey::new("acme", scope, kind, name);
        let all = self.entities.0.lock().unwrap();
        all.get(&key.path()).map(|r| r.body.clone())
    }

    pub fn advance(&self, by: Duration) {
        *self.clock.0.lock().unwrap() += by;
    }

    /// A request-flow context for org `acme`, environment `test`.
    pub fn ctx(&self) -> MessageContext {
        let services = Services {
            organization: "acme".into(),
            environment: "test".into(),
            entities: self.entities.clone(),
            counters: Arc::new(Unused),
            cache: self.cache.clone(),
            tokens: Arc::new(MemoryTokenStore::new(self.clock.clone(), PURGE)),
            clock: self.clock.clone(),
            http: self.http.clone(),
            flows: self.flows.clone(),
        };
        MessageContext::with_services(super::request(), Arc::new(services))
    }
}
