//! The conformance suite against the Redis adapters. Runs only with the
//! `redis` feature and a `REDIS_URL` (e.g. `redis://127.0.0.1:6379`);
//! without the variable every test reports "skipped" and passes.
#![cfg(feature = "redis")]
mod suite;

use gw_store::StoreConfig;
use gw_testkit::FakeClock;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use suite::Fixture;

/// Each test gets its own key prefix so tests cannot see each other.
fn unique_prefix() -> String {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("gwtest:{nanos}:{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

async fn fixture() -> Option<Fixture> {
    let url = std::env::var("REDIS_URL").ok()?;
    let clock = Arc::new(FakeClock::default());
    let config = StoreConfig::redis(&url)
        .with_key_prefix(&unique_prefix())
        .with_feed_capacity(8);
    Some(Fixture {
        stores: config.build(clock.clone()).await.unwrap(),
        clock,
        feed_capacity: 8,
        settle: Duration::from_millis(500),
        guard: None,
    })
}

conformance!(fixture());
