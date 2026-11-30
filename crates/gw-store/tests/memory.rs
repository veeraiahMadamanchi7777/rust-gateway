//! The conformance suite against the in-memory adapters.
mod suite;

use gw_store::StoreConfig;
use gw_testkit::FakeClock;
use std::sync::Arc;
use std::time::Duration;
use suite::Fixture;

async fn fixture() -> Option<Fixture> {
    let clock = Arc::new(FakeClock::default());
    let config = StoreConfig::memory().with_feed_capacity(8);
    Some(Fixture {
        stores: config.build(clock.clone()).await.unwrap(),
        clock,
        feed_capacity: 8,
        settle: Duration::ZERO,
        guard: None,
    })
}

conformance!(fixture());
