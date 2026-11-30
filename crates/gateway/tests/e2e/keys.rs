//! API keys and quotas managed through the management API, honoured at
//! once by the traffic port.

use crate::support::*;
use crate::weather::deployed;
use gw_testkit::MockBackend;
use reqwest::Method;

#[tokio::test(flavor = "multi_thread")]
async fn exceeding_the_product_quota_gets_the_quota_violation_fault() {
    let gw = Gw::start().await;
    let backend = MockBackend::start().await;
    target_servers(&gw, &backend).await;
    deploy(&gw, weather_zip(gw.dir.path())).await;
    let key = consumer(&gw, 2).await;
    let path = format!("/v1/weather/current?apikey={key}");
    assert!(eventually(|| async { gw.get(&path).await.status() == 200 }).await);
    assert_eq!(gw.get(&path).await.status(), 200, "the second call of two");

    let response = gw.get(&path).await;
    assert_eq!(response.status(), 429);
    assert_eq!(
        response.headers()["x-fault-name"],
        "QuotaViolation",
        "AM-DefaultFault"
    );
    let body: serde_json::Value = response.json().await.unwrap();
    assert_eq!(
        body["fault"]["detail"]["errorcode"],
        "policies.ratelimit.QuotaViolation"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_revoked_key_is_rejected_and_an_approved_one_works_again() {
    let (gw, _backend, key) = deployed().await;
    let path = format!("/v1/weather/current?apikey={key}");
    assert!(eventually(|| async { gw.get(&path).await.status() == 200 }).await);

    let at = format!("/developers/ada@example.com/apps/weather-app/keys/{key}");
    gw.admin(Method::POST, &format!("{at}?action=revoke"), None)
        .await;
    let response = gw.get(&path).await;
    assert_eq!(
        response.status(),
        401,
        "no rebuild needed: the policy reads the key live"
    );
    assert_eq!(response.headers()["x-fault-name"], "ApiKeyNotApproved");

    gw.admin(Method::POST, &format!("{at}?action=approve"), None)
        .await;
    assert_eq!(gw.get(&path).await.status(), 200);
}
