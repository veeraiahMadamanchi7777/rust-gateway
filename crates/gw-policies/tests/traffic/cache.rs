use crate::common::{fixture_policy, policy, run, text, var, World};
use gw_core::{Message, MessageContext, Value};
use std::time::Duration;

fn client(world: &World, id: &str) -> MessageContext {
    let mut request = Message::request("GET", "/v1/weather/forecast");
    request.query.push(("client_id".into(), id.into()));
    world.ctx(request)
}

async fn populate(world: &World, id: &str, value: &str) {
    let mut ctx = client(world, id);
    ctx.set("flowVar", value);
    run(&fixture_policy("cache/populate.xml"), &mut ctx)
        .await
        .unwrap();
}

async fn lookup(world: &World, id: &str) -> MessageContext {
    let mut ctx = client(world, id);
    run(&fixture_policy("cache/lookup.xml"), &mut ctx)
        .await
        .unwrap();
    ctx
}

#[tokio::test]
async fn a_populated_value_is_found_by_lookup_with_the_same_key() {
    let world = World::new();
    populate(&world, "abc", "token-1").await;
    let ctx = lookup(&world, "abc").await;
    assert_eq!(text(&ctx, "cached.token").as_deref(), Some("token-1"));
    assert_eq!(var(&ctx, "lookupcache.LC-1.cachehit"), Value::Bool(true));
    assert_eq!(
        text(&ctx, "lookupcache.LC-1.assignto").as_deref(),
        Some("cached.token")
    );
    let key = text(&ctx, "lookupcache.LC-1.cachekey").unwrap();
    assert!(key.ends_with("UserToken__apiAccessToken__abc"), "{key}");
}

#[tokio::test]
async fn a_miss_leaves_the_variable_unset() {
    let world = World::new();
    populate(&world, "abc", "token-1").await;
    let ctx = lookup(&world, "other").await;
    assert_eq!(var(&ctx, "lookupcache.LC-1.cachehit"), Value::Bool(false));
    assert_eq!(text(&ctx, "cached.token"), None);
}

#[tokio::test]
async fn an_entry_expires_after_its_timeout() {
    let world = World::new();
    populate(&world, "abc", "token-1").await;
    world.clock.advance(Duration::from_secs(299));
    assert_eq!(
        var(&lookup(&world, "abc").await, "lookupcache.LC-1.cachehit"),
        Value::Bool(true)
    );
    world.clock.advance(Duration::from_secs(2));
    assert_eq!(
        var(&lookup(&world, "abc").await, "lookupcache.LC-1.cachehit"),
        Value::Bool(false)
    );
}

async fn key_for(scope: &str) -> String {
    let config = format!(
        r#"<LookupCache name="LC-1"><CacheKey><KeyFragment>k</KeyFragment></CacheKey>
        {scope}<AssignTo>v</AssignTo></LookupCache>"#
    );
    let world = World::new();
    let mut ctx = world.get();
    run(&policy(&config), &mut ctx).await.unwrap();
    text(&ctx, "lookupcache.LC-1.cachekey").unwrap()
}

#[tokio::test]
async fn scope_decides_the_key_prefix() {
    assert_eq!(key_for("").await, "acme__test__weather__default__k");
    assert_eq!(
        key_for("<Scope>Exclusive</Scope>").await,
        "acme__test__weather__default__k"
    );
    assert_eq!(key_for("<Scope>Global</Scope>").await, "acme__test__k");
    assert_eq!(
        key_for("<Scope>Application</Scope>").await,
        "acme__test__weather__k"
    );
    assert_eq!(
        key_for("<Scope>Proxy</Scope>").await,
        "acme__test__weather__default__k"
    );
}

#[tokio::test]
async fn invalidate_removes_one_entry_or_every_entry_with_the_prefix() {
    let world = World::new();
    populate(&world, "abc", "1").await;
    populate(&world, "xyz", "2").await;
    let mut ctx = client(&world, "abc");
    run(&fixture_policy("cache/invalidate.xml"), &mut ctx)
        .await
        .unwrap();
    assert_eq!(
        var(&lookup(&world, "abc").await, "lookupcache.LC-1.cachehit"),
        Value::Bool(false)
    );
    assert_eq!(
        var(&lookup(&world, "xyz").await, "lookupcache.LC-1.cachehit"),
        Value::Bool(true)
    );

    populate(&world, "abc", "1").await;
    run(
        &fixture_policy("cache/invalidate_purge.xml"),
        &mut world.get(),
    )
    .await
    .unwrap();
    for id in ["abc", "xyz"] {
        let hit = var(&lookup(&world, id).await, "lookupcache.LC-1.cachehit");
        assert_eq!(hit, Value::Bool(false), "{id}");
    }
}

async fn hit_after(expiry: &str, wait: Duration) -> Value {
    let populate = format!(
        r#"<PopulateCache name="PC-1"><CacheKey><KeyFragment>k</KeyFragment></CacheKey>
        <ExpirySettings>{expiry}</ExpirySettings><Source>flowVar</Source></PopulateCache>"#
    );
    let lookup = r#"<LookupCache name="LC-1"><CacheKey><KeyFragment>k</KeyFragment></CacheKey>
        <AssignTo>v</AssignTo></LookupCache>"#;
    let world = World::new();
    let mut ctx = world.get();
    ctx.set("flowVar", "x");
    ctx.set("ttl", 60i64);
    run(&policy(&populate), &mut ctx).await.unwrap();
    world.clock.advance(wait);
    let mut ctx = world.get();
    run(&policy(lookup), &mut ctx).await.unwrap();
    var(&ctx, "lookupcache.LC-1.cachehit")
}

#[tokio::test]
async fn expiry_can_be_a_time_of_day_a_date_or_a_variable() {
    // The fake clock starts at 2024-01-01 00:00:00 UTC.
    let (hit, miss) = (Value::Bool(true), Value::Bool(false));
    let minutes = |m: u64| Duration::from_secs(m * 60);
    let time_of_day = "<TimeOfDay>00:10:00</TimeOfDay>";
    assert_eq!(hit_after(time_of_day, minutes(9)).await, hit);
    assert_eq!(hit_after(time_of_day, minutes(11)).await, miss);
    let date = "<ExpiryDate>01-02-2024</ExpiryDate>";
    assert_eq!(hit_after(date, minutes(23 * 60)).await, hit);
    assert_eq!(hit_after(date, minutes(25 * 60)).await, miss);
    let by_ref = r#"<TimeoutInSeconds ref="ttl">600</TimeoutInSeconds>"#;
    assert_eq!(hit_after(by_ref, minutes(2)).await, miss);
}

/// A cache that answers after a minute.
struct SlowCache;

#[async_trait::async_trait]
impl gw_core::ports::CacheStore for SlowCache {
    async fn get(&self, _key: &str) -> gw_core::ports::StoreResult<Option<Vec<u8>>> {
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        Ok(Some(b"late".to_vec()))
    }

    async fn put(
        &self,
        _key: &str,
        _value: Vec<u8>,
        _ttl: std::time::Duration,
    ) -> gw_core::ports::StoreResult<()> {
        Ok(())
    }

    async fn remove(&self, _key: &str) -> gw_core::ports::StoreResult<()> {
        Ok(())
    }

    async fn remove_prefix(&self, _prefix: &str) -> gw_core::ports::StoreResult<()> {
        Ok(())
    }
}

fn slow_world() -> crate::common::World {
    let world = crate::common::World::new();
    let services = gw_core::Services {
        organization: world.services.organization.clone(),
        environment: world.services.environment.clone(),
        entities: world.services.entities.clone(),
        counters: world.services.counters.clone(),
        cache: std::sync::Arc::new(SlowCache),
        clock: world.services.clock.clone(),
        http: world.services.http.clone(),
        flows: world.services.flows.clone(),
    };
    crate::common::World {
        services: std::sync::Arc::new(services),
        ..world
    }
}

// Apigee: reference/policies/lookup-cache-policy#CacheLookupTimeoutInSeconds
// (default 12 seconds; a lookup that takes longer is a cache miss).
#[tokio::test(start_paused = true)]
async fn a_lookup_slower_than_the_timeout_is_a_cache_miss() {
    let world = slow_world();
    let lookup = crate::common::policy(
        "<LookupCache name=\"LC\"><CacheKey><KeyFragment>k</KeyFragment></CacheKey>\
         <AssignTo>found</AssignTo></LookupCache>",
    );
    let mut ctx = world.get();
    let started = tokio::time::Instant::now();
    crate::common::run(&lookup, &mut ctx).await.unwrap();
    assert_eq!(started.elapsed(), std::time::Duration::from_secs(12));
    let hit = crate::common::var(&ctx, "lookupcache.LC.cachehit");
    assert_eq!(hit, gw_core::Value::Bool(false));
    assert_eq!(crate::common::var(&ctx, "found"), gw_core::Value::Null);
}

// Apigee: reference/policies/response-cache-policy#CacheLookupTimeoutInSeconds
#[tokio::test(start_paused = true)]
async fn a_configured_lookup_timeout_replaces_the_default() {
    let world = slow_world();
    let cache = crate::common::policy(
        "<ResponseCache name=\"RC\"><CacheKey><KeyFragment>k</KeyFragment></CacheKey>\
         <ExpirySettings><TimeoutInSeconds>60</TimeoutInSeconds></ExpirySettings>\
         <CacheLookupTimeoutInSeconds>5</CacheLookupTimeoutInSeconds></ResponseCache>",
    );
    let mut ctx = world.get();
    let started = tokio::time::Instant::now();
    crate::common::run(&cache, &mut ctx).await.unwrap();
    assert_eq!(started.elapsed(), std::time::Duration::from_secs(5));
    let hit = crate::common::var(&ctx, "responsecache.RC.cachehit");
    assert_eq!(hit, gw_core::Value::Bool(false));
}
