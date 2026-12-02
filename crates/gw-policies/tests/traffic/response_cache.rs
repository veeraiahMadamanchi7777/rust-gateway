use crate::common::{fixture_policy, run, text, var, World};
use gw_core::{Message, MessageContext, Policy, Value};
use std::sync::Arc;
use std::time::Duration;

struct Proxy {
    world: World,
    policy: Arc<dyn Policy>,
}

impl Proxy {
    fn new() -> Proxy {
        Proxy {
            world: World::new(),
            policy: fixture_policy("cache/response.xml"),
        }
    }

    /// One request through the request-flow and response-flow attachment,
    /// with `backend` answering when the cache does not.
    async fn call(&self, mut ctx: MessageContext, backend: Message) -> MessageContext {
        run(&self.policy, &mut ctx).await.unwrap();
        if var(&ctx, "responsecache.RC-1.cachehit") != Value::Bool(true) {
            ctx.set_response(backend);
        }
        ctx.in_response = true;
        run(&self.policy, &mut ctx).await.unwrap();
        ctx
    }

    async fn get(&self, backend: Message) -> MessageContext {
        self.call(self.world.get(), backend).await
    }
}

fn answer(status: u16, body: &str) -> Message {
    let mut response = Message::response(status);
    response.headers.set("Content-Type", "application/json");
    response.body = body.as_bytes().to_vec();
    response
}

#[tokio::test]
async fn a_cached_response_is_served_on_the_next_request() {
    let proxy = Proxy::new();
    let first = proxy.get(answer(200, "one")).await;
    assert_eq!(
        var(&first, "responsecache.RC-1.cachehit"),
        Value::Bool(false)
    );
    assert!(text(&first, "responsecache.RC-1.cachekey")
        .unwrap()
        .contains("/v1/weather/forecast"));

    let second = proxy.get(answer(200, "two")).await;
    assert_eq!(
        var(&second, "responsecache.RC-1.cachehit"),
        Value::Bool(true)
    );
    assert_eq!(second.response().content(), "one");
    assert_eq!(second.response().status, 200);
    assert_eq!(
        second.response().headers.get("content-type"),
        Some("application/json")
    );

    proxy.world.clock.advance(Duration::from_secs(601));
    assert_eq!(
        proxy.get(answer(200, "three")).await.response().content(),
        "three"
    );
}

#[tokio::test]
async fn skip_cache_lookup_goes_to_the_backend_and_refreshes_the_entry() {
    let proxy = Proxy::new();
    proxy.get(answer(200, "one")).await;
    let mut ctx = proxy.world.get();
    ctx.request.headers.set("bypass-cache", "true");
    assert_eq!(
        proxy
            .call(ctx, answer(200, "two"))
            .await
            .response()
            .content(),
        "two"
    );
    assert_eq!(
        proxy.get(answer(200, "three")).await.response().content(),
        "two"
    );
}

#[tokio::test]
async fn error_responses_and_skipped_populations_are_not_cached() {
    let proxy = Proxy::new();
    proxy.get(answer(500, "broken")).await;
    assert_eq!(
        proxy.get(answer(200, "one")).await.response().content(),
        "one"
    );

    let proxy = Proxy::new();
    let mut skipped = answer(200, "private");
    skipped.headers.set("x-no-store", "true");
    proxy.get(skipped).await;
    assert_eq!(
        proxy.get(answer(200, "one")).await.response().content(),
        "one"
    );
}

#[tokio::test]
async fn response_cache_headers_can_shorten_the_time_to_live() {
    let proxy = Proxy::new();
    let mut short = answer(200, "one");
    short.headers.set("Cache-Control", "public, max-age=30");
    proxy.get(short).await;
    proxy.world.clock.advance(Duration::from_secs(31));
    assert_eq!(
        proxy.get(answer(200, "two")).await.response().content(),
        "two"
    );
}

#[tokio::test]
async fn accept_headers_are_part_of_the_key() {
    let proxy = Proxy::new();
    let asking = |accept: &str| {
        let mut ctx = proxy.world.get();
        ctx.request.headers.set("Accept", accept);
        ctx
    };
    proxy
        .call(asking("application/json"), answer(200, "json"))
        .await;
    let xml = proxy.call(asking("text/xml"), answer(200, "xml")).await;
    assert_eq!(xml.response().content(), "xml");
    let json = proxy
        .call(asking("application/json"), answer(200, "other"))
        .await;
    assert_eq!(json.response().content(), "json");
}
