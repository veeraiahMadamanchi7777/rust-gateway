use gw_core::ports::*;

#[test]
fn entity_key_paths_are_stable() {
    let key = |scope, kind, name| EntityKey::new("acme", scope, kind, name).path();
    assert_eq!(
        key(Scope::Organization, EntityKind::ApiProduct, "gold"),
        "acme/org/ApiProduct/gold"
    );
    assert_eq!(
        key(
            Scope::Environment("test".into()),
            EntityKind::TargetServer,
            "target1"
        ),
        "acme/env/test/TargetServer/target1"
    );
    assert_eq!(
        key(Scope::Proxy("weather".into()), EntityKind::KeyValueMap, "m"),
        "acme/proxy/weather/KeyValueMap/m"
    );
}

#[test]
fn records_round_trip_as_json() {
    let record = Record {
        key: EntityKey::new(
            "acme",
            Scope::Organization,
            EntityKind::Developer,
            "a@example.com",
        ),
        version: 3,
        body: serde_json::json!({"firstName": "A"}),
    };
    let text = serde_json::to_string(&record).unwrap();
    assert_eq!(serde_json::from_str::<Record>(&text).unwrap(), record);
}

/// Every port must be usable as a trait object, since adapters are chosen
/// at start-up from configuration.
#[test]
fn ports_are_object_safe() {
    fn _stores(_: &dyn EntityStore, _: &dyn BlobStore, _: &dyn ChangeFeed) {}
    fn _hot(_: &dyn CounterStore, _: &dyn CacheStore, _: &dyn Clock) {}
    let _: &dyn Clock = &SystemClock;
}
