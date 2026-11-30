use super::Fixture;
use std::time::Duration;

const MINUTE: Duration = Duration::from_secs(60);

pub async fn counts_within_a_window(f: &Fixture) {
    let counters = &f.stores.counters;
    assert_eq!(counters.get("quota:app1").await.unwrap(), 0);
    assert_eq!(
        counters.increment("quota:app1", 1, MINUTE).await.unwrap(),
        1
    );
    assert_eq!(
        counters.increment("quota:app1", 4, MINUTE).await.unwrap(),
        5
    );
    assert_eq!(counters.get("quota:app1").await.unwrap(), 5);
}

pub async fn window_expires_by_the_clock(f: &Fixture) {
    let counters = &f.stores.counters;
    counters.increment("k", 2, MINUTE).await.unwrap();
    f.clock.advance(Duration::from_secs(30));
    // A later increment joins the window; it does not extend it.
    assert_eq!(counters.increment("k", 1, MINUTE).await.unwrap(), 3);
    f.clock.advance(Duration::from_secs(29));
    assert_eq!(counters.get("k").await.unwrap(), 3);

    f.clock.advance(Duration::from_secs(1));
    assert_eq!(
        counters.get("k").await.unwrap(),
        0,
        "expired 60s after creation"
    );
    assert_eq!(counters.increment("k", 1, MINUTE).await.unwrap(), 1);
    f.clock.advance(Duration::from_secs(59));
    assert_eq!(counters.get("k").await.unwrap(), 1, "a new window started");
    f.clock.advance(Duration::from_secs(1));
    assert_eq!(counters.increment("k", 7, MINUTE).await.unwrap(), 7);
}

pub async fn reset_and_independent_keys(f: &Fixture) {
    let counters = &f.stores.counters;
    counters.increment("a", 3, MINUTE).await.unwrap();
    counters.increment("b", 5, MINUTE).await.unwrap();
    counters.reset("a").await.unwrap();
    counters.reset("never-set").await.unwrap();
    assert_eq!(counters.get("a").await.unwrap(), 0);
    assert_eq!(counters.get("b").await.unwrap(), 5);
    assert_eq!(counters.increment("a", 1, MINUTE).await.unwrap(), 1);
}

pub async fn concurrent_increments_all_count(f: &Fixture) {
    let mut tasks = Vec::new();
    for _ in 0..40 {
        let counters = f.stores.counters.clone();
        tasks.push(tokio::spawn(async move {
            counters.increment("shared", 1, MINUTE).await.unwrap()
        }));
    }
    let mut totals = Vec::new();
    for task in tasks {
        totals.push(task.await.unwrap());
    }
    totals.sort_unstable();
    assert_eq!(totals, (1..=40).collect::<Vec<u64>>(), "no increment lost");
}

pub async fn increment_within_stops_at_the_limit(f: &Fixture) {
    let counters = &f.stores.counters;
    assert_eq!(
        counters.increment_within("k", 2, MINUTE, 3).await.unwrap(),
        2
    );
    assert_eq!(
        counters.increment_within("k", 2, MINUTE, 3).await.unwrap(),
        4
    );
    assert_eq!(counters.get("k").await.unwrap(), 2, "nothing was added");
    assert_eq!(
        counters.increment_within("k", 1, MINUTE, 3).await.unwrap(),
        3
    );
    f.clock.advance(MINUTE);
    assert_eq!(
        counters.increment_within("k", 3, MINUTE, 3).await.unwrap(),
        3
    );
}
