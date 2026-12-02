//! Deployments and flow hooks take effect without a restart.

use crate::support::*;
use crate::weather::deployed;
use reqwest::Method;
use serde_json::json;
use std::path::{Path, PathBuf};

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_dir(&path, &target);
        } else {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

/// The weatherapi example with an extra response header.
fn second_revision(dir: &Path) -> PathBuf {
    let copy = dir.join("weatherapi-v2");
    copy_dir(&example("weatherapi"), &copy);
    let policy = copy.join("apiproxy/policies/AM-AddCorsHeaders.xml");
    let text = std::fs::read_to_string(&policy).unwrap();
    let extra = "<Header name=\"X-Revision\">2</Header>\n      <Header name=\"X-Request-Id\">";
    std::fs::write(
        &policy,
        text.replace("<Header name=\"X-Request-Id\">", extra),
    )
    .unwrap();
    copy
}

/// A shared flow that stamps the response.
fn stamp_flow(dir: &Path) -> PathBuf {
    let root = dir.join("stamp/sharedflowbundle");
    std::fs::create_dir_all(root.join("sharedflows")).unwrap();
    std::fs::create_dir_all(root.join("policies")).unwrap();
    let write = |path: &str, text: &str| std::fs::write(root.join(path), text).unwrap();
    write("stamp.xml", "<SharedFlowBundle revision=\"1\" name=\"stamp\"><Policies><Policy>AM-Stamp</Policy></Policies><SharedFlows><SharedFlow>default</SharedFlow></SharedFlows></SharedFlowBundle>");
    write(
        "sharedflows/default.xml",
        "<SharedFlow name=\"default\"><Step><Name>AM-Stamp</Name></Step></SharedFlow>",
    );
    write("policies/AM-Stamp.xml", "<AssignMessage name=\"AM-Stamp\"><Set><Headers><Header name=\"X-Hook\">post-proxy</Header></Headers></Set><AssignTo createNew=\"false\" type=\"response\"/></AssignMessage>");
    dir.join("stamp")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_revision_is_served_without_a_restart() {
    let (gw, _backend, key) = deployed().await;
    let path = format!("/v1/weather/current?apikey={key}");
    assert!(eventually(|| async { gw.get(&path).await.status() == 200 }).await);
    assert!(gw.get(&path).await.headers().get("x-revision").is_none());

    let rev = deploy(&gw, second_revision(gw.dir.path())).await;
    assert_eq!(rev, "2");
    let revised = || async {
        gw.get(&path)
            .await
            .headers()
            .get("x-revision")
            .is_some_and(|v| v == "2")
    };
    assert!(eventually(revised).await, "revision 2 serves");
    let deployments = gw.admin(Method::GET, "/deployments", None).await;
    assert_eq!(deployments["deployments"][0]["revision"], "2");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_flow_hook_runs_once_attached_and_stops_once_detached() {
    let (gw, _backend, key) = deployed().await;
    let path = format!("/v1/weather/current?apikey={key}");
    assert!(eventually(|| async { gw.get(&path).await.status() == 200 }).await);
    deploy(&gw, stamp_flow(gw.dir.path())).await;

    let hook = "/environments/test/flowhooks/PostProxyFlowHook";
    gw.admin(Method::PUT, hook, Some(json!({"sharedFlow": "stamp"})))
        .await;
    let stamped = || async {
        gw.get(&path)
            .await
            .headers()
            .get("x-hook")
            .is_some_and(|v| v == "post-proxy")
    };
    assert!(eventually(stamped).await, "the hook runs");

    gw.admin(Method::DELETE, hook, None).await;
    let plain = || async { gw.get(&path).await.headers().get("x-hook").is_none() };
    assert!(eventually(plain).await, "the hook stops");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_revision_that_cannot_build_is_refused_and_the_old_one_keeps_serving() {
    let (gw, _backend, key) = deployed().await;
    let path = format!("/v1/weather/current?apikey={key}");
    assert!(eventually(|| async { gw.get(&path).await.status() == 200 }).await);
    gw.admin(
        Method::DELETE,
        "/environments/test/targetservers/weather-backend-2",
        None,
    )
    .await;

    let args = gateway::deploy::Args {
        path: example("weatherapi"),
        env: "test".into(),
        name: None,
        config: None,
        profile: None,
        target: gw.target(),
    };
    let error = gateway::deploy::deploy(&args).await.unwrap_err();
    assert!(error.contains("weather-backend-2"), "{error}");
    assert_eq!(gw.get(&path).await.status(), 200);
}

/// A one-policy proxy on `/v1/second`, unrelated to weatherapi.
fn second_proxy(dir: &Path) -> PathBuf {
    let root = dir.join("second/apiproxy");
    std::fs::create_dir_all(root.join("proxies")).unwrap();
    let write = |path: &str, text: &str| std::fs::write(root.join(path), text).unwrap();
    write("second.xml", "<APIProxy revision=\"1\" name=\"second\"><ProxyEndpoints><ProxyEndpoint>default</ProxyEndpoint></ProxyEndpoints></APIProxy>");
    write("proxies/default.xml", "<ProxyEndpoint name=\"default\"><HTTPProxyConnection><BasePath>/v1/second</BasePath></HTTPProxyConnection><RouteRule name=\"none\"/></ProxyEndpoint>");
    dir.join("second")
}

#[tokio::test(flavor = "multi_thread")]
async fn deploying_one_proxy_keeps_the_others_compiled_form() {
    let (gw, _backend, key) = deployed().await;
    let path = format!("/v1/weather/current?apikey={key}");
    assert!(eventually(|| async { gw.get(&path).await.status() == 200 }).await);
    let weather = |gw: &Gw| {
        let deployment = gw.instance.gateway.deployment();
        let env = deployment.environment("test").unwrap();
        let found = env.proxies.iter().find(|p| p.name == "weatherapi");
        found.unwrap().clone()
    };
    let before = weather(&gw);

    deploy(&gw, second_proxy(gw.dir.path())).await;
    assert!(eventually(|| async { gw.get("/v1/second").await.status() == 200 }).await);
    let after = weather(&gw);
    assert!(
        std::sync::Arc::ptr_eq(&before, &after),
        "weatherapi was recompiled when another proxy was deployed"
    );
}
