//! The conformance suite: one set of tests, run against every adapter.
//! Each adapter's test file builds a [`Fixture`] and calls `conformance!`.
//! Tests reach the stores only through the port traits.
#![allow(dead_code)]

pub mod blob;
pub mod cache;
pub mod counter;
pub mod entity;
pub mod entity_race;
pub mod feed;
pub mod token;
pub mod window_log;

use gw_core::ports::{EntityKey, EntityKind, Scope};
use gw_store::Stores;
use gw_testkit::FakeClock;
use std::sync::Arc;
use std::time::Duration;

pub struct Fixture {
    pub stores: Stores,
    /// The clock the stores were built with.
    pub clock: Arc<FakeClock>,
    /// How many changes a subscriber may leave unread before it lags.
    pub feed_capacity: usize,
    /// How long a published change may take to reach a subscriber.
    pub settle: Duration,
    /// Keeps a temporary data directory alive for the test.
    pub guard: Option<Box<dyn std::any::Any + Send>>,
}

impl Fixture {
    pub fn clock_now(&self) -> std::time::SystemTime {
        gw_core::ports::Clock::now(self.clock.as_ref())
    }
}

pub fn org_key(kind: EntityKind, name: &str) -> EntityKey {
    EntityKey::new("acme", Scope::Organization, kind, name)
}

pub fn env_key(env: &str, kind: EntityKind, name: &str) -> EntityKey {
    EntityKey::new("acme", Scope::Environment(env.into()), kind, name)
}

/// Generates one `#[tokio::test]` per suite function. `$make` is an async
/// expression giving `Option<Fixture>`; `None` skips (adapter unavailable).
#[macro_export]
macro_rules! conformance {
    ($make:expr; $($module:ident :: $name:ident),+ $(,)?) => {$(
        #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
        async fn $name() {
            match $make.await {
                Some(fixture) => suite::$module::$name(&fixture).await,
                None => eprintln!("skipped: adapter not available"),
            }
        }
    )+};
    ($make:expr) => {
        $crate::conformance!($make;
            entity::create_and_update,
            entity::delete_removes_the_record,
            entity::expected_absent_creates_only,
            entity::expected_version_updates_only,
            entity::list_by_org_scope_kind,
            entity::unusual_names_round_trip,
            entity_race::one_concurrent_create_wins,
            entity_race::one_concurrent_update_wins,
            feed::put_and_delete_are_announced,
            feed::every_subscriber_hears_changes,
            feed::lagging_subscriber_gets_resync,
            counter::counts_within_a_window,
            counter::window_expires_by_the_clock,
            counter::reset_and_independent_keys,
            counter::concurrent_increments_all_count,
            counter::increment_within_stops_at_the_limit,
            window_log::counts_exactly_the_last_window,
            window_log::a_limit_keeps_a_request_out_of_the_log,
            window_log::take_gives_back_the_oldest_weight,
            cache::put_get_overwrite,
            cache::remove_forgets_one_entry,
            cache::entries_expire_by_the_clock,
            cache::remove_prefix_removes_only_matches,
            cache::remove_prefix_is_not_a_pattern,
            blob::round_trip,
            blob::unusual_keys_round_trip,
            token::put_get_overwrite_by_kind,
            token::delete_forgets_one_token,
            token::list_by_app_and_end_user,
            token::purged_three_days_after_expiry,
            token::token_writes_are_not_announced,
        );
    };
}
