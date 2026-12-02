//! The storage ports, wrapped to count the calls that fail. A missing
//! record or a version conflict is an answer, not a failure.

use super::Metrics;
use async_trait::async_trait;
use gw_core::ports::{
    CacheStore, CounterStore, EntityKey, EntityKind, EntityStore, Expected, Record, Scope,
    StoreError, StoreResult, WindowAdd, WindowTotal,
};
use std::sync::Arc;
use std::time::Duration;

pub struct Counted<S: ?Sized> {
    inner: Arc<S>,
    metrics: Arc<Metrics>,
    store: &'static str,
}

impl<S: ?Sized> Counted<S> {
    fn seen<T>(&self, result: StoreResult<T>) -> StoreResult<T> {
        let failed = matches!(
            &result,
            Err(StoreError::Unavailable(_) | StoreError::Invalid(_))
        );
        if failed {
            self.metrics.store_error(self.store);
        }
        result
    }
}

pub fn counters(inner: Arc<dyn CounterStore>, metrics: &Arc<Metrics>) -> Arc<dyn CounterStore> {
    let (metrics, store) = (metrics.clone(), "counters");
    Arc::new(Counted {
        inner,
        metrics,
        store,
    })
}

pub fn cache(inner: Arc<dyn CacheStore>, metrics: &Arc<Metrics>) -> Arc<dyn CacheStore> {
    let (metrics, store) = (metrics.clone(), "cache");
    Arc::new(Counted {
        inner,
        metrics,
        store,
    })
}

pub fn entities(inner: Arc<dyn EntityStore>, metrics: &Arc<Metrics>) -> Arc<dyn EntityStore> {
    let (metrics, store) = (metrics.clone(), "entities");
    Arc::new(Counted {
        inner,
        metrics,
        store,
    })
}

#[async_trait]
impl CounterStore for Counted<dyn CounterStore> {
    async fn increment(&self, key: &str, by: u64, window: Duration) -> StoreResult<u64> {
        self.seen(self.inner.increment(key, by, window).await)
    }

    async fn get(&self, key: &str) -> StoreResult<u64> {
        self.seen(self.inner.get(key).await)
    }

    async fn increment_within(
        &self,
        key: &str,
        by: u64,
        window: Duration,
        limit: u64,
    ) -> StoreResult<u64> {
        let counted = self.inner.increment_within(key, by, window, limit);
        self.seen(counted.await)
    }

    async fn reset(&self, key: &str) -> StoreResult<()> {
        self.seen(self.inner.reset(key).await)
    }

    async fn window_add(&self, key: &str, add: &WindowAdd) -> StoreResult<Option<WindowTotal>> {
        self.seen(self.inner.window_add(key, add).await)
    }

    async fn window_take(&self, key: &str, amount: Option<u64>) -> StoreResult<()> {
        self.seen(self.inner.window_take(key, amount).await)
    }
}

#[async_trait]
impl CacheStore for Counted<dyn CacheStore> {
    async fn get(&self, key: &str) -> StoreResult<Option<Vec<u8>>> {
        self.seen(self.inner.get(key).await)
    }

    async fn put(&self, key: &str, value: Vec<u8>, ttl: Duration) -> StoreResult<()> {
        self.seen(self.inner.put(key, value, ttl).await)
    }

    async fn remove(&self, key: &str) -> StoreResult<()> {
        self.seen(self.inner.remove(key).await)
    }

    async fn remove_prefix(&self, prefix: &str) -> StoreResult<()> {
        self.seen(self.inner.remove_prefix(prefix).await)
    }
}

#[async_trait]
impl EntityStore for Counted<dyn EntityStore> {
    async fn get(&self, key: &EntityKey) -> StoreResult<Option<Record>> {
        self.seen(self.inner.get(key).await)
    }

    async fn get_within(&self, key: &EntityKey, max_age: Duration) -> StoreResult<Option<Record>> {
        self.seen(self.inner.get_within(key, max_age).await)
    }

    async fn list(&self, org: &str, scope: &Scope, kind: EntityKind) -> StoreResult<Vec<Record>> {
        self.seen(self.inner.list(org, scope, kind).await)
    }

    async fn put(
        &self,
        key: &EntityKey,
        body: serde_json::Value,
        expected: Expected,
    ) -> StoreResult<u64> {
        self.seen(self.inner.put(key, body, expected).await)
    }

    async fn delete(&self, key: &EntityKey) -> StoreResult<bool> {
        self.seen(self.inner.delete(key).await)
    }
}
