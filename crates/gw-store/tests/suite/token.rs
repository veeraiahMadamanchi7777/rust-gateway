use super::{org_key, Fixture};
use gw_core::ports::{EntityKind, Expected, TokenEntry, TokenFilter, TokenKind, TokenStore};
use serde_json::json;
use std::time::Duration;

const HOUR: Duration = Duration::from_secs(3600);
const DAY: Duration = Duration::from_secs(24 * 3600);

fn entry(f: &Fixture, body: &str, app: &str, user: &str, life: Option<Duration>) -> TokenEntry {
    TokenEntry {
        body: body.as_bytes().to_vec(),
        app_id: app.into(),
        end_user: user.into(),
        expires: life.map(|life| f.clock_now() + life),
    }
}

async fn text(store: &dyn TokenStore, kind: TokenKind, name: &str) -> Option<String> {
    let body = store.get("acme", kind, name).await.unwrap();
    body.map(|bytes| String::from_utf8(bytes).unwrap())
}

async fn listed(store: &dyn TokenStore, kind: TokenKind, filter: TokenFilter<'_>) -> Vec<String> {
    let bodies = store.list("acme", kind, filter).await.unwrap();
    let mut found: Vec<String> = bodies
        .into_iter()
        .map(|b| String::from_utf8(b).unwrap())
        .collect();
    found.sort();
    found
}

pub async fn put_get_overwrite_by_kind(f: &Fixture) {
    let store = f.stores.tokens.as_ref();
    let a = entry(f, r#"{"t":"a"}"#, "app1", "", Some(HOUR));
    store.put("acme", TokenKind::Access, "t1", a).await.unwrap();
    let got = text(store, TokenKind::Access, "t1").await;
    assert_eq!(got.as_deref(), Some(r#"{"t":"a"}"#));
    assert_eq!(text(store, TokenKind::Refresh, "t1").await, None);
    let other = store.get("other", TokenKind::Access, "t1").await.unwrap();
    assert_eq!(other, None);
    let b = entry(f, r#"{"t":"b"}"#, "app1", "", Some(HOUR));
    store.put("acme", TokenKind::Access, "t1", b).await.unwrap();
    let got = text(store, TokenKind::Access, "t1").await;
    assert_eq!(got.as_deref(), Some(r#"{"t":"b"}"#));
}

pub async fn delete_forgets_one_token(f: &Fixture) {
    let store = f.stores.tokens.as_ref();
    let a = entry(f, "a", "app1", "", Some(HOUR));
    store.put("acme", TokenKind::Access, "t1", a).await.unwrap();
    assert!(store.delete("acme", TokenKind::Access, "t1").await.unwrap());
    assert!(!store.delete("acme", TokenKind::Access, "t1").await.unwrap());
    assert_eq!(text(store, TokenKind::Access, "t1").await, None);
}

pub async fn list_by_app_and_end_user(f: &Fixture) {
    let store = f.stores.tokens.as_ref();
    let put = |name: &'static str, app: &'static str, user: &'static str| {
        let e = entry(f, name, app, user, Some(HOUR));
        async move {
            store
                .put("acme", TokenKind::Refresh, name, e)
                .await
                .unwrap()
        }
    };
    put("r1", "app1", "ada").await;
    put("r2", "app1", "bob").await;
    put("r3", "app2", "ada").await;
    let other = entry(f, "x", "app1", "ada", Some(HOUR));
    store
        .put("acme", TokenKind::Access, "a1", other)
        .await
        .unwrap();
    assert_eq!(
        listed(store, TokenKind::Refresh, TokenFilter::App("app1")).await,
        ["r1", "r2"]
    );
    assert_eq!(
        listed(store, TokenKind::Refresh, TokenFilter::EndUser("ada")).await,
        ["r1", "r3"]
    );
    assert!(listed(store, TokenKind::Refresh, TokenFilter::App("none"))
        .await
        .is_empty());
    store
        .delete("acme", TokenKind::Refresh, "r1")
        .await
        .unwrap();
    assert_eq!(
        listed(store, TokenKind::Refresh, TokenFilter::App("app1")).await,
        ["r2"]
    );
}

/// Apigee keeps an expired token three days before purging it.
pub async fn purged_three_days_after_expiry(f: &Fixture) {
    let store = f.stores.tokens.as_ref();
    let e = entry(f, "short", "app1", "ada", Some(HOUR));
    store.put("acme", TokenKind::Code, "c1", e).await.unwrap();
    let forever = entry(f, "forever", "app1", "ada", None);
    store
        .put("acme", TokenKind::Code, "c2", forever)
        .await
        .unwrap();
    f.clock.advance(HOUR + 2 * DAY);
    assert_eq!(
        text(store, TokenKind::Code, "c1").await.as_deref(),
        Some("short")
    );
    f.clock.advance(DAY);
    assert_eq!(text(store, TokenKind::Code, "c1").await, None);
    assert_eq!(
        listed(store, TokenKind::Code, TokenFilter::App("app1")).await,
        ["forever"]
    );
    assert!(!store.delete("acme", TokenKind::Code, "c1").await.unwrap());
    assert_eq!(
        text(store, TokenKind::Code, "c2").await.as_deref(),
        Some("forever")
    );
}

/// Tokens are not records: writing one is not announced on the feed.
pub async fn token_writes_are_not_announced(f: &Fixture) {
    let mut stream = f.stores.feed.subscribe().await.unwrap();
    let e = entry(f, "t", "app1", "", Some(HOUR));
    f.stores
        .tokens
        .put("acme", TokenKind::Access, "t", e)
        .await
        .unwrap();
    f.stores
        .tokens
        .delete("acme", TokenKind::Access, "t")
        .await
        .unwrap();
    let key = org_key(EntityKind::ApiProxy, "marker");
    f.stores
        .entities
        .put(&key, json!(1), Expected::Any)
        .await
        .unwrap();
    let first = tokio::time::timeout(Duration::from_secs(5), stream.next()).await;
    let first = first.expect("a change arrived").expect("the feed is open");
    assert_eq!(first, gw_core::ports::Change::Put { key, version: 1 });
}
