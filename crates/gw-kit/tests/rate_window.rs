use async_trait::async_trait;
use gw_core::ports::{CounterStore, StoreResult};
use gw_kit::{RateWindow, WindowKind};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Counters that expire against a time the test sets.
#[derive(Default)]
struct Counters {
    now: Mutex<Duration>,
    items: Mutex<HashMap<String, (u64, Duration)>>,
}

impl Counters {
    fn at(&self, seconds: u64) -> SystemTime {
        *self.now.lock().unwrap() = Duration::from_secs(seconds);
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    fn live(&self, key: &str) -> u64 {
        let now = *self.now.lock().unwrap();
        let items = self.items.lock().unwrap();
        items
            .get(key)
            .filter(|(_, until)| *until > now)
            .map_or(0, |(count, _)| *count)
    }
}

#[async_trait]
impl CounterStore for Counters {
    async fn increment(&self, key: &str, by: u64, window: Duration) -> StoreResult<u64> {
        let (current, now) = (self.live(key), *self.now.lock().unwrap());
        let mut items = self.items.lock().unwrap();
        let until = if current == 0 {
            now + window
        } else {
            items[key].1
        };
        items.insert(key.to_string(), (current + by, until));
        Ok(current + by)
    }

    async fn get(&self, key: &str) -> StoreResult<u64> {
        Ok(self.live(key))
    }

    async fn reset(&self, key: &str) -> StoreResult<()> {
        self.items.lock().unwrap().remove(key);
        Ok(())
    }
}

const MINUTE: Duration = Duration::from_secs(60);

#[tokio::test]
async fn a_flexi_window_opens_at_the_first_request() {
    let counters = Counters::default();
    let window = RateWindow::new(WindowKind::Flexi, MINUTE);
    let first = window
        .add(&counters, "k", counters.at(100), 1)
        .await
        .unwrap();
    assert_eq!(
        (first.used, first.expires_at),
        (1, UNIX_EPOCH + Duration::from_secs(160))
    );
    let second = window
        .add(&counters, "k", counters.at(130), 2)
        .await
        .unwrap();
    assert_eq!((second.used, second.expires_at), (3, first.expires_at));
    let peeked = window.peek(&counters, "k", counters.at(140)).await.unwrap();
    assert_eq!(peeked.used, 3, "peeking counts nothing");
    let later = window
        .add(&counters, "k", counters.at(161), 1)
        .await
        .unwrap();
    assert_eq!(later.used, 1, "a new window");
}

#[tokio::test]
async fn a_calendar_window_ends_on_its_boundary() {
    let counters = Counters::default();
    let start = UNIX_EPOCH + Duration::from_secs(30);
    let window = RateWindow::new(WindowKind::Calendar { start }, MINUTE);
    let count = window
        .add(&counters, "k", counters.at(100), 1)
        .await
        .unwrap();
    assert_eq!(count.expires_at, UNIX_EPOCH + Duration::from_secs(150));
    let next = window
        .add(&counters, "k", counters.at(150), 1)
        .await
        .unwrap();
    assert_eq!(next.used, 1);
}

#[tokio::test]
async fn a_rolling_window_carries_part_of_the_previous_interval() {
    let counters = Counters::default();
    let window = RateWindow::new(WindowKind::Rolling, MINUTE);
    let first = window
        .add(&counters, "k", counters.at(120), 10)
        .await
        .unwrap();
    assert_eq!(first.used, 10);
    let half_later = window
        .add(&counters, "k", counters.at(210), 1)
        .await
        .unwrap();
    assert_eq!(half_later.used, 6, "half of the previous 10, plus 1");
    let much_later = window
        .add(&counters, "k", counters.at(400), 1)
        .await
        .unwrap();
    assert_eq!(much_later.used, 1);
}

#[tokio::test]
async fn restore_gives_back_part_or_all_of_a_count() {
    let counters = Counters::default();
    for kind in [WindowKind::Flexi, WindowKind::Rolling] {
        let (window, key) = (RateWindow::new(kind, MINUTE), format!("{kind:?}"));
        let now = counters.at(600);
        window.add(&counters, &key, now, 5).await.unwrap();
        RateWindow::restore(&counters, &key, now, Some(2))
            .await
            .unwrap();
        assert_eq!(
            window.peek(&counters, &key, now).await.unwrap().used,
            3,
            "{kind:?}"
        );
        RateWindow::restore(&counters, &key, now, None)
            .await
            .unwrap();
        assert_eq!(
            window.peek(&counters, &key, now).await.unwrap().used,
            0,
            "{kind:?}"
        );
    }
}
