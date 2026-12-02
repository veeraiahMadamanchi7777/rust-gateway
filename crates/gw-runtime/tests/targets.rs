//! Load balancing over named target servers: algorithms, retry, removal
//! after MaxFailures, the fallback server.

mod support;

use support::*;

#[tokio::test]
async fn round_robin_takes_each_server_in_turn_and_appends_the_path() {
    let (a, b) = (Backend::start("a").await, Backend::start("b").await);
    let endpoint = balanced(vec![server("a"), server("b")], vec![node("Path", "/base")]);
    let gw = start_balanced(endpoint, &[("a", a.port), ("b", b.port)]).await;

    assert_eq!(gw.bodies("/lb", 4).await, ["a", "b", "a", "b"]);
    assert_eq!(
        gw.get("/lb/x?y=1").await.header("x-seen-uri"),
        "/base/x?y=1"
    );
}

#[tokio::test]
async fn weighted_gives_a_server_turns_in_proportion_to_its_weight() {
    let (a, b) = (Backend::start("a").await, Backend::start("b").await);
    let algorithm = node("Algorithm", "Weighted");
    let endpoint = balanced(vec![algorithm, weighted("a", 1), weighted("b", 2)], vec![]);
    let gw = start_balanced(endpoint, &[("a", a.port), ("b", b.port)]).await;

    gw.bodies("/lb", 9).await;

    assert_eq!((a.hits(), b.hits()), (3, 6));
}

#[tokio::test]
async fn a_request_is_retried_on_the_next_server_when_one_is_down() {
    let live = Backend::start("live").await;
    let endpoint = balanced(vec![server("dead"), server("live")], vec![]);
    let gw = start_balanced(
        endpoint,
        &[("dead", dead_port().await), ("live", live.port)],
    )
    .await;

    assert_eq!(gw.bodies("/lb", 4).await, ["live", "live", "live", "live"]);
}

#[tokio::test]
async fn without_retry_a_down_server_fails_its_requests() {
    let live = Backend::start("live").await;
    let children = vec![
        server("dead"),
        server("live"),
        node("RetryEnabled", "false"),
    ];
    let gw = start_balanced(
        balanced(children, vec![]),
        &[("dead", dead_port().await), ("live", live.port)],
    )
    .await;

    let statuses = [gw.get("/lb").await.status, gw.get("/lb").await.status];

    assert_eq!(statuses, [503, 200]);
}

#[tokio::test]
async fn a_server_leaves_the_rotation_after_max_failures() {
    let live = Backend::start("live").await;
    let children = vec![
        server("dead"),
        server("live"),
        node("MaxFailures", "2"),
        node("RetryEnabled", "false"),
    ];
    let gw = start_balanced(
        balanced(children, vec![]),
        &[("dead", dead_port().await), ("live", live.port)],
    )
    .await;
    let mut statuses = Vec::new();
    for _ in 0..8 {
        statuses.push(gw.get("/lb").await.status);
    }

    // Two failures on the dead server, then it is no longer chosen.
    assert_eq!(statuses.iter().filter(|s| **s == 503).count(), 2);
    assert_eq!(&statuses[4..], [200, 200, 200, 200]);
}

#[tokio::test]
async fn an_unhealthy_response_code_counts_as_a_failure_and_is_retried() {
    let (bad, good) = (Backend::start("bad").await, Backend::start("good").await);
    let unhealthy = parent("ServerUnhealthyResponse", vec![node("ResponseCode", "503")]);
    let children = vec![
        server("bad"),
        server("good"),
        node("MaxFailures", "1"),
        unhealthy,
    ];
    let gw = start_balanced(
        balanced(children, vec![]),
        &[("bad", bad.port), ("good", good.port)],
    )
    .await;
    // Only `bad` answers 503: `good` is asked for a path without /status/.
    let endpoint_path = "/lb/status/503";

    let first = gw.get(endpoint_path).await;

    assert_eq!(first.header("x-backend"), "good");
    assert_eq!(bad.hits(), 1);
    gw.bodies("/lb", 3).await;
    assert_eq!(bad.hits(), 1, "the unhealthy server left the rotation");
}

#[tokio::test]
async fn the_fallback_server_is_used_only_when_all_others_are_out() {
    let (main, spare) = (Backend::start("main").await, Backend::start("spare").await);
    let children = vec![server("main"), fallback("spare"), node("MaxFailures", "1")];
    let gw = start_balanced(
        balanced(children, vec![]),
        &[("main", main.port), ("spare", spare.port)],
    )
    .await;

    assert_eq!(gw.bodies("/lb", 3).await, ["main", "main", "main"]);
    main.stop().await;

    assert_eq!(gw.bodies("/lb", 2).await, ["spare", "spare"]);
}

#[tokio::test]
async fn no_server_left_is_a_503_fault() {
    let children = vec![server("dead"), node("MaxFailures", "1")];
    let gw = start_balanced(balanced(children, vec![]), &[("dead", dead_port().await)]).await;

    let (first, second) = (gw.get("/lb").await, gw.get("/lb").await);

    assert_eq!((first.status, second.status), (503, 503));
    assert!(second
        .body
        .contains("messaging.adaptors.http.flow.NoActiveTargets"));
}

#[tokio::test]
async fn a_load_balancer_naming_an_unknown_server_fails_the_deployment() {
    let proxy = proxy("lb", "/lb")
        .target(balanced(vec![server("ghost")], vec![]))
        .build();
    let builder = harness::builder(Default::default(), None);

    let error = builder
        .build(&spec(vec![proxy]))
        .await
        .err()
        .expect("must not build");

    assert!(
        error
            .to_string()
            .contains("target server `ghost` is not defined"),
        "{error}"
    );
}

/// Apigee: reference/endpoint-properties-reference (`connect.timeout.millis`:
/// with a LoadBalancer and RetryEnabled, the connection is retried up to
/// three times).
#[tokio::test]
async fn a_request_is_retried_at_most_three_times() {
    let mut backends = vec![];
    for name in ["s1", "s2", "s3", "s4", "s5"] {
        backends.push((name, Backend::start(name).await));
    }
    let unhealthy = parent("ServerUnhealthyResponse", vec![node("ResponseCode", "503")]);
    let mut children: Vec<_> = backends.iter().map(|(n, _)| server(n)).collect();
    children.push(unhealthy);
    let ports: Vec<_> = backends.iter().map(|(n, b)| (*n, b.port)).collect();
    let gw = start_balanced(balanced(children, vec![]), &ports).await;

    gw.get("/lb/status/503").await;

    let attempts: usize = backends.iter().map(|(_, b)| b.hits()).sum();
    assert_eq!(attempts, 4, "one attempt and three retries");
}
