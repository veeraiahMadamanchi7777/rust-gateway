use gw_core::ports::{EntityKey, EntityKind, Expected, HttpError, OutboundRequest, Scope};
use gw_core::{Fault, Message, Variables};
use gw_testkit::{request, TestServices};
use serde_json::json;
use std::time::Duration;

fn outbound(url: &str) -> OutboundRequest {
    OutboundRequest {
        url: url.to_string(),
        message: Message::request("GET", "/"),
        timeout: Duration::from_secs(1),
    }
}

#[tokio::test]
async fn http_fake_replays_scripted_responses_and_records_requests() {
    let kit = TestServices::new();
    let mut created = Message::response(201);
    created.body = b"made".to_vec();
    kit.http.respond_with(created.clone());
    kit.http.fail_with(HttpError::Connect("refused".into()));

    let http = &kit.services.http;
    assert_eq!(http.send(outbound("http://a/1")).await.unwrap(), created);
    let failed = http.send(outbound("http://a/2")).await;
    assert_eq!(failed, Err(HttpError::Connect("refused".into())));
    // With the script used up, the fallback answers: an empty 200.
    assert_eq!(http.send(outbound("http://a/3")).await.unwrap().status, 200);

    kit.http.set_fallback(Message::response(503));
    assert_eq!(http.send(outbound("http://a/4")).await.unwrap().status, 503);
    let urls: Vec<String> = kit.http.requests().into_iter().map(|r| r.url).collect();
    assert_eq!(
        urls,
        ["http://a/1", "http://a/2", "http://a/3", "http://a/4"]
    );
    assert_eq!(kit.http.last_request().unwrap().url, "http://a/4");
}

#[tokio::test]
async fn flow_fake_records_calls_and_runs_scripted_flows() {
    let kit = TestServices::new();
    kit.flows.on("add-header", |ctx| {
        ctx.request.headers.set("x-shared", "yes");
        Ok(())
    });
    kit.flows
        .fail("deny", Fault::new("Denied", "test.Denied", 403, "no"));

    let mut ctx = request("GET", "/").services(&kit).build();
    let flows = &kit.services.flows;
    flows.invoke("add-header", &mut ctx).await.unwrap();
    assert_eq!(ctx.request.headers.get("x-shared"), Some("yes"));
    assert_eq!(
        flows.invoke("deny", &mut ctx).await.unwrap_err().name,
        "Denied"
    );
    flows.invoke("unscripted", &mut ctx).await.unwrap();
    assert_eq!(kit.flows.calls(), ["add-header", "deny", "unscripted"]);
}

#[tokio::test]
async fn services_are_wired_to_memory_stores_and_the_fake_clock() {
    let kit = TestServices::for_env("acme", "prod");
    assert_eq!(kit.services.organization, "acme");
    assert_eq!(kit.services.environment, "prod");

    let key = EntityKey::new("acme", Scope::Organization, EntityKind::ApiProduct, "gold");
    kit.services
        .entities
        .put(&key, json!({}), Expected::Absent)
        .await
        .unwrap();
    assert!(kit.stores.entities.get(&key).await.unwrap().is_some());

    let minute = Duration::from_secs(60);
    kit.services
        .counters
        .increment("c", 1, minute)
        .await
        .unwrap();
    kit.services.cache.put("k", vec![1], minute).await.unwrap();
    let before = kit.services.clock.now();
    kit.clock.advance(minute);
    assert_eq!(kit.services.clock.now(), before + minute);
    assert_eq!(kit.services.counters.get("c").await.unwrap(), 0);
    assert_eq!(kit.services.cache.get("k").await.unwrap(), None);
}

#[test]
fn context_builder_sets_the_request_and_variables() {
    let kit = TestServices::new();
    let ctx = request("POST", "/orders")
        .header("Content-Type", "application/json")
        .query("limit", "10")
        .body(r#"{"id":1}"#)
        .var("apiproxy.name", "orders")
        .var("retries", 3i64)
        .services(&kit)
        .build();
    assert_eq!(ctx.request.verb, "POST");
    assert_eq!(
        ctx.get("request.header.content-type"),
        Some("application/json".into())
    );
    assert_eq!(ctx.get("request.queryparam.limit"), Some("10".into()));
    assert_eq!(ctx.get("request.content"), Some(r#"{"id":1}"#.into()));
    assert_eq!(ctx.get("apiproxy.name"), Some("orders".into()));
    assert_eq!(ctx.get("retries"), Some(3i64.into()));
    assert_eq!(ctx.services().unwrap().organization, "test-org");

    // Without `.services`, the context has none, as in `MessageContext::new`.
    assert!(request("GET", "/").build().services().is_err());
}

#[test]
fn context_builder_can_start_in_the_response_flow() {
    let mut reply = Message::response(404);
    reply.headers.set("x-backend", "b1");
    let ctx = request("GET", "/").response(reply).build();
    assert!(ctx.in_response);
    assert_eq!(ctx.get("message.status.code"), Some(404i64.into()));
    assert_eq!(ctx.get("response.header.x-backend"), Some("b1".into()));
}
