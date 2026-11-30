use super::Fixture;
use gw_core::ports::CacheStore;
use std::time::Duration;

const MINUTE: Duration = Duration::from_secs(60);

/// The cached value as text, for short assertions.
async fn cached(cache: &dyn CacheStore, key: &str) -> Option<String> {
    let value = cache.get(key).await.unwrap();
    value.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

async fn put(cache: &dyn CacheStore, key: &str, value: &str, ttl: Duration) {
    cache
        .put(key, value.as_bytes().to_vec(), ttl)
        .await
        .unwrap();
}

pub async fn put_get_overwrite(f: &Fixture) {
    let cache = f.stores.cache.as_ref();
    assert_eq!(cached(cache, "k").await, None);
    put(cache, "k", "one", MINUTE).await;
    assert_eq!(cached(cache, "k").await.as_deref(), Some("one"));
    cache.put("k", vec![0, 255, 10], MINUTE).await.unwrap();
    assert_eq!(cache.get("k").await.unwrap(), Some(vec![0, 255, 10]));
    put(cache, "empty", "", MINUTE).await;
    assert_eq!(cached(cache, "empty").await.as_deref(), Some(""));
}

pub async fn remove_forgets_one_entry(f: &Fixture) {
    let cache = f.stores.cache.as_ref();
    put(cache, "k", "one", MINUTE).await;
    put(cache, "kk", "two", MINUTE).await;
    cache.remove("k").await.unwrap();
    cache.remove("never-set").await.unwrap();
    assert_eq!(cached(cache, "k").await, None);
    assert_eq!(cached(cache, "kk").await.as_deref(), Some("two"));
}

pub async fn entries_expire_by_the_clock(f: &Fixture) {
    let cache = f.stores.cache.as_ref();
    put(cache, "short", "s", MINUTE).await;
    put(cache, "long", "l", MINUTE * 10).await;
    f.clock.advance(Duration::from_secs(59));
    assert_eq!(cached(cache, "short").await.as_deref(), Some("s"));
    f.clock.advance(Duration::from_secs(1));
    assert_eq!(cached(cache, "short").await, None);
    assert_eq!(cached(cache, "long").await.as_deref(), Some("l"));

    // Writing again starts a new lifetime.
    put(cache, "short", "again", MINUTE).await;
    f.clock.advance(Duration::from_secs(59));
    assert_eq!(cached(cache, "short").await.as_deref(), Some("again"));
}

pub async fn remove_prefix_removes_only_matches(f: &Fixture) {
    let cache = f.stores.cache.as_ref();
    let keys = [
        "resp:weather:/a",
        "resp:weather:/b",
        "resp:news:/a",
        "resp",
        "kvm:x",
    ];
    for key in keys {
        put(cache, key, key, MINUTE).await;
    }
    cache.remove_prefix("resp:weather:").await.unwrap();
    let mut left = Vec::new();
    for key in keys {
        left.extend(cached(cache, key).await);
    }
    assert_eq!(left, ["resp:news:/a", "resp", "kvm:x"]);
    cache
        .remove_prefix("nothing-has-this-prefix")
        .await
        .unwrap();
    assert_eq!(cached(cache, "kvm:x").await.as_deref(), Some("kvm:x"));
}

/// A prefix is literal text, never a pattern.
pub async fn remove_prefix_is_not_a_pattern(f: &Fixture) {
    let cache = f.stores.cache.as_ref();
    put(cache, "a*[1]?:x", "1", MINUTE).await;
    put(cache, "abc1d:x", "2", MINUTE).await;
    cache.remove_prefix("a*[1]?:").await.unwrap();
    assert_eq!(cached(cache, "a*[1]?:x").await, None);
    assert_eq!(cached(cache, "abc1d:x").await.as_deref(), Some("2"));
}
