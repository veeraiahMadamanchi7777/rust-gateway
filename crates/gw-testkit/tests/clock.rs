use gw_core::ports::Clock;
use gw_testkit::FakeClock;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn stands_still_until_moved() {
    let clock = FakeClock::default();
    let start = clock.now();
    assert_eq!(
        start,
        UNIX_EPOCH + Duration::from_secs(FakeClock::START_SECS)
    );
    assert_eq!(clock.now(), start);

    clock.advance(Duration::from_secs(90));
    assert_eq!(clock.now(), start + Duration::from_secs(90));
    clock.set(UNIX_EPOCH);
    assert_eq!(clock.now(), UNIX_EPOCH);
    assert_eq!(
        FakeClock::at_unix(5).now(),
        UNIX_EPOCH + Duration::from_secs(5)
    );
}
