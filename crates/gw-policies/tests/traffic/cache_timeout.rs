//! `<CacheLookupTimeoutInSeconds>` against a cache that is too slow.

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
        local: world.services.local.clone(),
        cache: std::sync::Arc::new(SlowCache),
        tokens: world.services.tokens.clone(),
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
