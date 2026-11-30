//! The deployment snapshot: build errors, and atomic replacement while
//! requests are in flight.

mod support;

use gw_runtime::DeployError;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use support::*;

async fn build_error(proxy: gw_bundle::ApiProxy) -> DeployError {
    let builder = harness::builder(Default::default(), None);
    builder
        .build(&spec(vec![proxy]))
        .await
        .err()
        .expect("must not build")
}

#[tokio::test]
async fn a_policy_that_fails_to_build_fails_the_deployment() {
    let error = build_error(
        proxy("p", "/p")
            .policy(policy("Broken", "bad", vec![]))
            .build(),
    )
    .await;

    assert!(matches!(error, DeployError::Policy { .. }), "{error:?}");
    assert!(error.to_string().contains("broken on purpose"));
}

#[tokio::test]
async fn an_unsupported_policy_type_fails_the_deployment() {
    let error = build_error(
        proxy("p", "/p")
            .policy(policy("Mystery", "m", vec![]))
            .build(),
    )
    .await;

    assert!(
        error
            .to_string()
            .contains("policy type `Mystery` is not supported"),
        "{error}"
    );
}

#[tokio::test]
async fn a_step_naming_a_missing_policy_fails_the_deployment() {
    let proxy = proxy("p", "/p")
        .endpoint(|e| e.pre_flow.request = steps(&["ghost"]))
        .build();

    let error = build_error(proxy).await;

    assert!(
        matches!(error, DeployError::UnknownPolicy { .. }),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_route_rule_naming_a_missing_target_fails_the_deployment() {
    let proxy = proxy("p", "/p")
        .route(route("r", None, to_endpoint("ghost")))
        .build();

    assert!(matches!(
        build_error(proxy).await,
        DeployError::UnknownTarget { .. }
    ));
}

#[tokio::test]
async fn two_proxies_on_one_base_path_fail_the_deployment() {
    let builder = harness::builder(Default::default(), None);
    let proxies = vec![proxy("a", "/same").build(), proxy("b", "/same").build()];

    let error = builder
        .build(&spec(proxies))
        .await
        .err()
        .expect("must not build");

    assert!(
        matches!(error, DeployError::BasePathConflict { .. }),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_new_deployment_serves_the_next_request() {
    let (old, new) = (Backend::start("old").await, Backend::start("new").await);
    let to = |backend: &Backend| {
        proxy("s", "/s")
            .target(target("default", &backend.url()))
            .build()
    };
    let gw = start(spec(vec![to(&old)])).await;
    assert_eq!(gw.get("/s").await.body, "old");

    gw.deploy(spec(vec![to(&new), proxy("extra", "/extra").build()]))
        .await;

    assert_eq!(gw.get("/s").await.body, "new");
    assert_eq!(gw.get("/extra").await.status, 200);
}

/// Requests keep flowing while deployments are swapped back and forth;
/// every one is answered, by one snapshot or the other.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn deployments_swap_under_load_without_a_failed_request() {
    let (one, two) = (Backend::start("one").await, Backend::start("two").await);
    let to = |backend: &Backend| {
        proxy("s", "/s")
            .target(target("default", &backend.url()))
            .build()
    };
    let (first, second) = (spec(vec![to(&one)]), spec(vec![to(&two)]));
    let gw = Arc::new(start(first.clone()).await);
    let done = Arc::new(AtomicBool::new(false));
    let mut clients = Vec::new();
    for _ in 0..8 {
        let (gw, done) = (gw.clone(), done.clone());
        clients.push(tokio::spawn(async move {
            let mut seen = Vec::new();
            while !done.load(Ordering::Relaxed) {
                let reply = gw.get("/s").await;
                seen.push((reply.status, reply.body));
            }
            seen
        }));
    }
    for round in 0..20 {
        gw.deploy(if round % 2 == 0 {
            second.clone()
        } else {
            first.clone()
        })
        .await;
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    done.store(true, Ordering::Relaxed);

    let mut bodies = std::collections::BTreeSet::new();
    for client in clients {
        for (status, body) in client.await.unwrap() {
            assert_eq!(status, 200, "body: {body}");
            bodies.insert(body);
        }
    }
    assert_eq!(bodies.into_iter().collect::<Vec<_>>(), ["one", "two"]);
}
