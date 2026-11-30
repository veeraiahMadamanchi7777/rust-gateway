//! Health monitors put a removed server back once it answers again.

mod support;

use gw_core::Element;
use std::time::Duration;
use support::*;

async fn recovers_with(monitor: Element) {
    let port = dead_port().await;
    let spare = Backend::start("spare").await;
    let children = vec![server("main"), fallback("spare"), node("MaxFailures", "1")];
    let endpoint = balanced(children, vec![monitor]);
    let gw = start_balanced(endpoint, &[("main", port), ("spare", spare.port)]).await;
    assert_eq!(gw.bodies("/lb", 2).await, ["spare", "spare"]);

    let _main = Backend::start_on(port, "main").await;
    let mut body = String::new();
    for _ in 0..40 {
        body = gw.get("/lb").await.body;
        if body == "main" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    assert_eq!(body, "main", "the monitor put the server back");
}

#[tokio::test]
async fn a_tcp_monitor_restores_a_server_that_accepts_connections_again() {
    recovers_with(tcp_monitor(1)).await;
}

#[tokio::test]
async fn an_http_monitor_restores_a_server_that_answers_the_expected_code() {
    recovers_with(http_monitor(1, "/healthz", 200)).await;
}

#[tokio::test]
async fn an_http_monitor_removes_a_server_whose_check_fails() {
    let (sick, well) = (Backend::start("sick").await, Backend::start("well").await);
    // The probe path answers 200 only on the backend named `well`.
    let children = vec![server("sick"), server("well"), node("MaxFailures", "1")];
    let endpoint = balanced(children, vec![http_monitor(1, "/only/well", 200)]);
    let gw = start_balanced(endpoint, &[("sick", sick.port), ("well", well.port)]).await;

    let mut bodies = Vec::new();
    for _ in 0..40 {
        bodies = gw.bodies("/lb", 2).await;
        if bodies == ["well", "well"] {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    assert_eq!(bodies, ["well", "well"]);
}
