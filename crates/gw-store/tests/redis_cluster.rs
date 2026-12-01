//! A Redis in cluster mode is refused with a clear message. Needs the
//! `redis` feature and `redis-server` on the path; skipped otherwise.
#![cfg(feature = "redis")]

use gw_store::StoreConfig;
use gw_testkit::FakeClock;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

fn free_port() -> u16 {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.local_addr().unwrap().port()
}

#[tokio::test]
async fn a_redis_in_cluster_mode_is_refused() {
    let (port, dir) = (free_port(), tempfile::tempdir().unwrap());
    let server = Command::new("redis-server")
        .args(["--port", &port.to_string(), "--cluster-enabled", "yes"])
        .args(["--save", "", "--appendonly", "no"])
        .current_dir(dir.path())
        .stdout(Stdio::null())
        .spawn();
    let Ok(mut server) = server else {
        eprintln!("skipped: redis-server is not installed");
        return;
    };
    let config = StoreConfig::redis(&format!("redis://127.0.0.1:{port}"));
    let mut outcome = None;
    for _ in 0..50 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        match config.build(Arc::new(FakeClock::default())).await {
            Err(gw_core::ports::StoreError::Unavailable(_)) => continue,
            other => {
                outcome = Some(other.map(|_| ()));
                break;
            }
        }
    }
    let _ = server.kill();
    let error = outcome.expect("redis-server answered").unwrap_err();
    assert!(
        error.to_string().contains("Redis Cluster is not supported"),
        "{error}"
    );
}
