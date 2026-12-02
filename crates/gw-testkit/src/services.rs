use crate::{FakeClock, FakeFlowInvoker, FakeHttpClient};
use gw_core::Services;
use gw_store::memory::{
    LocalFeed, MemoryBlobStore, MemoryCacheStore, MemoryCounterStore, MemoryEntityStore,
    MemoryTokenStore,
};
use gw_store::Stores;
use std::sync::Arc;

/// Ready-made `Services` for a test: memory stores, a fake clock, a fake
/// HTTP client and a fake flow invoker. `services` is what the code under
/// test receives; the other fields are the same objects, kept by their
/// concrete types so the test can script and inspect them.
pub struct TestServices {
    pub services: Arc<Services>,
    pub clock: Arc<FakeClock>,
    pub http: Arc<FakeHttpClient>,
    pub flows: Arc<FakeFlowInvoker>,
    /// All storage ports, including the blob store and the change feed,
    /// which `Services` does not carry.
    pub stores: Stores,
}

impl TestServices {
    /// Services for organization `test-org`, environment `test-env`.
    pub fn new() -> Self {
        TestServices::for_env("test-org", "test-env")
    }

    pub fn for_env(organization: &str, environment: &str) -> Self {
        let clock = Arc::new(FakeClock::default());
        let http = Arc::new(FakeHttpClient::default());
        let flows = Arc::new(FakeFlowInvoker::default());
        let stores = memory_stores(&clock);
        let services = Arc::new(Services {
            organization: organization.to_string(),
            environment: environment.to_string(),
            entities: stores.entities.clone(),
            counters: stores.counters.clone(),
            local: gw_store::local_state(clock.clone()),
            cache: stores.cache.clone(),
            tokens: stores.tokens.clone(),
            clock: clock.clone(),
            http: http.clone(),
            flows: flows.clone(),
        });
        TestServices {
            services,
            clock,
            http,
            flows,
            stores,
        }
    }
}

impl Default for TestServices {
    fn default() -> Self {
        TestServices::new()
    }
}

fn memory_stores(clock: &Arc<FakeClock>) -> Stores {
    let feed = LocalFeed::default();
    Stores {
        entities: Arc::new(MemoryEntityStore::new(feed.clone())),
        blobs: Arc::new(MemoryBlobStore::default()),
        feed: Arc::new(feed),
        counters: Arc::new(MemoryCounterStore::new(clock.clone())),
        cache: Arc::new(MemoryCacheStore::new(clock.clone())),
        tokens: Arc::new(MemoryTokenStore::new(
            clock.clone(),
            gw_store::DEFAULT_TOKEN_PURGE,
        )),
    }
}
