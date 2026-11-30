use super::Fixture;
use gw_core::ports::{CounterStore, WindowAdd};
use std::time::Duration;

const MINUTE: Duration = Duration::from_secs(60);

async fn add(f: &Fixture, key: &str, weight: u64, limit: Option<u64>) -> (u64, bool) {
    let request = WindowAdd {
        now: gw_core::ports::Clock::now(&*f.clock),
        weight,
        length: MINUTE,
        limit,
    };
    let counters: &dyn CounterStore = &*f.stores.counters;
    let total = counters.window_add(key, &request).await.unwrap();
    let total = total.expect("the store keeps a window log");
    (total.total, total.recorded)
}

pub async fn counts_exactly_the_last_window(f: &Fixture) {
    assert_eq!(add(f, "w", 2, None).await, (2, true));
    f.clock.advance(Duration::from_secs(30));
    assert_eq!(add(f, "w", 3, None).await, (5, true));
    f.clock.advance(Duration::from_secs(29));
    assert_eq!(
        add(f, "w", 0, None).await,
        (5, false),
        "a read records nothing"
    );
    f.clock.advance(Duration::from_secs(1));
    assert_eq!(
        add(f, "w", 0, None).await.0,
        3,
        "the first entry is a minute old"
    );
    f.clock.advance(Duration::from_secs(30));
    assert_eq!(add(f, "w", 1, None).await, (1, true));
    assert_eq!(add(f, "other", 0, None).await.0, 0);
}

pub async fn a_limit_keeps_a_request_out_of_the_log(f: &Fixture) {
    assert_eq!(add(f, "w", 2, Some(3)).await, (2, true));
    assert_eq!(add(f, "w", 2, Some(3)).await, (2, false));
    assert_eq!(add(f, "w", 1, Some(3)).await, (3, true));
    f.clock.advance(MINUTE);
    assert_eq!(add(f, "w", 3, Some(3)).await, (3, true));
}

pub async fn take_gives_back_the_oldest_weight(f: &Fixture) {
    let counters = &f.stores.counters;
    add(f, "w", 3, None).await;
    f.clock.advance(Duration::from_secs(10));
    add(f, "w", 4, None).await;
    counters.window_take("w", Some(5)).await.unwrap();
    assert_eq!(add(f, "w", 0, None).await.0, 2);
    f.clock.advance(Duration::from_secs(50));
    assert_eq!(
        add(f, "w", 0, None).await.0,
        2,
        "what is left is the newer entry"
    );
    counters.window_take("w", None).await.unwrap();
    counters.window_take("never-set", Some(1)).await.unwrap();
    assert_eq!(add(f, "w", 0, None).await.0, 0);
}
