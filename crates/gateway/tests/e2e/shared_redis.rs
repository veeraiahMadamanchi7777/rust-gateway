//! Two gateway instances sharing a Redis: a key created through one is
//! honoured by the other, and a deployment made through one is served by
//! both. Skipped when `redis-server` is not installed.

use crate::support::*;
use gw_store::StoreConfig;
use gw_testkit::MockBackend;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

struct Redis(Child, u16);

impl Drop for Redis {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn redis_server(dir: &std::path::Path) -> Option<Redis> {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .ok()?
        .local_addr()
        .ok()?
        .port();
    let child = Command::new("redis-server")
        .args([
            "--port",
            &port.to_string(),
            "--save",
            "",
            "--appendonly",
            "no",
            "--dir",
        ])
        .arg(dir)
        .stdout(Stdio::null())
        .spawn()
        .ok()?;
    for _ in 0..50 {
        if tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .is_ok()
        {
            return Some(Redis(child, port));
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    None
}

#[tokio::test(flavor = "multi_thread")]
async fn two_instances_on_one_redis_agree_on_keys_and_deployments() {
    let dir = tempfile::tempdir().unwrap();
    let Some(redis) = redis_server(dir.path()).await else {
        eprintln!("redis-server is not available; skipping");
        return;
    };
    let url = format!("redis://127.0.0.1:{}", redis.1);
    let store = || StoreConfig::redis(&url).with_key_prefix("e2e");
    let first = Gw::start_with(store(), tempfile::tempdir().unwrap()).await;
    let second = Gw::start_with(store(), tempfile::tempdir().unwrap()).await;
    let backend = MockBackend::start().await;

    target_servers(&first, &backend).await;
    deploy(&first, weather_zip(first.dir.path())).await;
    let key = consumer(&first, 100).await;

    let path = format!("/v1/weather/current?apikey={key}");
    assert!(
        eventually(|| async { first.get(&path).await.status() == 200 }).await,
        "first serves"
    );
    assert!(
        eventually(|| async { second.get(&path).await.status() == 200 }).await,
        "second serves the key and the deployment"
    );
    assert_eq!(
        second.get("/v1/weather/current?apikey=nope").await.status(),
        401
    );
    drop(redis);
}
