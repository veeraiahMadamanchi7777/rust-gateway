use crate::medext_support::fakes::Fakes;
use crate::medext_support::{config_error, policy, var};
use gw_core::ports::{EntityKind, Scope};
use gw_core::Policy;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

fn kvm(name: &str) -> Arc<dyn Policy> {
    policy(&format!("key_value_map_operations/{name}.xml"))
}

fn env() -> Scope {
    Scope::Environment("test".into())
}

fn stored(fakes: &Fakes, scope: Scope, map: &str) -> Option<serde_json::Value> {
    fakes.stored(scope, EntityKind::KeyValueMap, map)
}

#[tokio::test]
async fn put_creates_the_map_and_get_reads_a_value_by_index() {
    let fakes = Fakes::default();
    let mut ctx = fakes.ctx();
    kvm("put_literal").execute(&mut ctx).await.unwrap();
    let record = stored(&fakes, env(), "FooKVM").expect("the map is created");
    assert_eq!(record["name"], "FooKVM");
    assert_eq!(record["entry"][0]["name"], "FooKey_1");
    assert_eq!(record["entry"][0]["value"], "foo,bar");
    kvm("get_index").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "foo_variable").as_deref(), Some("bar"));
    assert_eq!(var(&ctx, "all_values").as_deref(), Some("foo,bar"));
    assert_eq!(var(&ctx, "missing"), None);
}

#[tokio::test]
async fn keys_and_values_can_come_from_variables_and_the_scope_is_honoured() {
    let fakes = Fakes::default();
    let mut ctx = fakes.ctx();
    ctx.set("apiproxy.name", "shortener");
    ctx.set("urlencoding.requesturl.hashed", "ed24");
    ctx.set("urlencoding.longurl.encoded", "http://tinyurl.com/38lwmlr");
    kvm("put_variables").execute(&mut ctx).await.unwrap();
    let record = stored(&fakes, Scope::Proxy("shortener".into()), "urlMapper").unwrap();
    assert_eq!(record["entry"][0]["name"], "targeturl__ed24");
    assert_eq!(
        record["entry"][0]["values"],
        json!(["http://tinyurl.com/38lwmlr", "abc"])
    );
}

fn seed_foo(fakes: &Fakes, scope: Scope, value: &str) {
    let body = json!({"name": "FooKVM", "entry": [{"name": "FooKey_1", "value": value},
                                                   {"name": "k", "value": "org-wide"}]});
    fakes.seed(scope, EntityKind::KeyValueMap, "FooKVM", body);
}

#[tokio::test]
async fn put_without_override_only_writes_missing_keys_and_delete_removes() {
    let fakes = Fakes::default();
    seed_foo(&fakes, env(), "original");
    let mut ctx = fakes.ctx();
    kvm("put_no_override").execute(&mut ctx).await.unwrap();
    let record = stored(&fakes, env(), "FooKVM").unwrap();
    assert_eq!(record["entry"][0]["value"], "original");
    assert_eq!(record["entry"][2]["name"], "FooKey_2");
    kvm("delete").execute(&mut ctx).await.unwrap();
    let record = stored(&fakes, env(), "FooKVM").unwrap();
    let names: Vec<_> = record["entry"].as_array().unwrap().iter().collect();
    assert!(names.iter().all(|e| e["name"] != "FooKey_1"), "{record}");
}

#[tokio::test]
async fn reads_are_cached_for_the_expiry_time_and_a_put_refreshes_the_cache() {
    let fakes = Fakes::default();
    seed_foo(&fakes, env(), "a,first");
    let mut ctx = fakes.ctx();
    kvm("get_index").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "foo_variable").as_deref(), Some("first"));
    let ttls: Vec<Duration> = fakes
        .cache
        .0
        .lock()
        .unwrap()
        .values()
        .map(|e| e.1)
        .collect();
    assert!(!ttls.is_empty() && ttls.iter().all(|t| *t == Duration::from_secs(600)));
    // A change made behind the gateway's back is not seen while cached.
    seed_foo(&fakes, env(), "a,second");
    kvm("get_index").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "foo_variable").as_deref(), Some("first"));
    // A put through the policy refreshes the cached entry at once.
    kvm("put_literal").execute(&mut ctx).await.unwrap();
    kvm("get_index").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "foo_variable").as_deref(), Some("bar"));
}

#[tokio::test]
async fn map_name_picks_the_map_at_run_time_with_a_literal_fallback() {
    let fakes = Fakes::default();
    seed_foo(&fakes, Scope::Organization, "x");
    let other = json!({"name": "other", "entry": [{"name": "k", "value": "from-other"}]});
    fakes.seed(Scope::Organization, EntityKind::KeyValueMap, "other", other);
    let mut ctx = fakes.ctx();
    kvm("map_name").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "value").as_deref(), Some("org-wide"));
    ctx.set("flow.variable", "other");
    kvm("map_name").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "value").as_deref(), Some("from-other"));
}

#[tokio::test]
async fn initial_entries_seed_the_map_before_the_first_operation() {
    let fakes = Fakes::default();
    let mut ctx = fakes.ctx();
    kvm("initial_entries").execute(&mut ctx).await.unwrap();
    assert_eq!(var(&ctx, "first").as_deref(), Some("v1"));
    let record = stored(&fakes, env(), "seeded").unwrap();
    assert_eq!(record["entry"][0]["value"], "v1,v2");
    assert_eq!(record["entry"][1]["value"], "v3");
}

#[tokio::test]
async fn an_empty_map_identifier_is_the_documented_runtime_fault() {
    let fakes = Fakes::default();
    let mut ctx = fakes.ctx();
    let fault = kvm("empty_identifier").execute(&mut ctx).await.unwrap_err();
    assert_eq!(
        fault.code,
        "steps.keyvaluemapoperations.UnsupportedOperationException"
    );
    assert_eq!(fault.status, 500);
}

#[test]
fn deployment_errors_name_the_documented_problem() {
    for (file, error) in [
        ("invalid_index", "InvalidIndex"),
        ("key_missing", "KeyIsMissing"),
        ("value_missing", "ValueIsMissing"),
    ] {
        let message = config_error(&format!("key_value_map_operations/{file}.xml"));
        assert!(message.contains(error), "{file}: {message}");
    }
}

/// The cache times of the entries the policy cached.
fn cached_ttls(fakes: &Fakes) -> Vec<Duration> {
    let entries = fakes.cache.0.lock().unwrap();
    entries.values().map(|e| e.1).collect()
}

// Apigee: reference/policies/key-value-map-operations-policy#ExpiryTimeInSecsElement
// The default is 300 seconds, and -1 or 0 also mean 300 seconds. These are
// checked here rather than in a scenario: the gateway clears a map's cached
// values whenever the map is written anywhere, so end to end the expiry time
// only bounds how stale a read can be when a change notification is lost.
#[tokio::test]
async fn expiry_defaults_to_300_seconds_and_minus_one_or_zero_mean_300() {
    for fixture in [
        "get_expiry_default",
        "get_expiry_minus_one",
        "get_expiry_zero",
    ] {
        let fakes = Fakes::default();
        seed_foo(&fakes, env(), "a,first");
        let mut ctx = fakes.ctx();
        kvm(fixture).execute(&mut ctx).await.unwrap();
        let ttls = cached_ttls(&fakes);
        assert!(!ttls.is_empty(), "{fixture}: nothing cached");
        assert!(
            ttls.iter().all(|t| *t == Duration::from_secs(300)),
            "{fixture}: {ttls:?}"
        );
    }
}
