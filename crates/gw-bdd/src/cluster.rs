//! Two gateways on one Redis, for behaviour the documentation describes
//! across nodes (a distributed quota). Scenarios that need it are tagged
//! `@needs-redis` and are left out when `redis-server` is not installed.

use crate::harness::Running;
use cucumber::gherkin::Scenario;
use gateway::Instance;
use gw_store::StoreConfig;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

pub const NEEDS_REDIS: &str = "needs-redis";

pub struct Cluster {
    pub second: Instance,
    redis: Child,
}

impl Drop for Cluster {
    fn drop(&mut self) {
        let _ = self.redis.kill();
        let _ = self.redis.wait();
    }
}

fn installed() -> bool {
    let mut version = Command::new("redis-server");
    version.arg("--version").stdout(Stdio::null());
    let run = version.stderr(Stdio::null()).status();
    run.is_ok_and(|status| status.success())
}

/// False for a `@needs-redis` scenario on a machine without `redis-server`.
pub fn can_run(scenario: &Scenario) -> bool {
    static INSTALLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let needs = scenario.tags.iter().any(|tag| tag == NEEDS_REDIS);
    !needs || *INSTALLED.get_or_init(installed)
}

async fn redis_server(dir: &std::path::Path) -> (Child, u16) {
    let free = std::net::TcpListener::bind("127.0.0.1:0").expect("a local port");
    let port = free.local_addr().expect("its address").port();
    drop(free);
    let mut command = Command::new("redis-server");
    command.args(["--port", &port.to_string(), "--save", "", "--appendonly"]);
    command.args(["no", "--dir"]).arg(dir).stdout(Stdio::null());
    let mut child = command.spawn().expect("redis-server starts");
    for _ in 0..100 {
        let connected = tokio::net::TcpStream::connect(("127.0.0.1", port)).await;
        if connected.is_ok() {
            return (child, port);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let _ = child.kill();
    let _ = child.wait();
    panic!("redis-server did not accept connections");
}

impl Cluster {
    /// Stop the shared Redis, so the gateways' stores fail.
    pub fn stop_redis(&mut self) {
        let _ = self.redis.kill();
        let _ = self.redis.wait();
    }

    /// Start Redis and two gateways on it; the first becomes the
    /// scenario's gateway, the second is kept here.
    pub async fn start() -> (Running, Cluster) {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let (redis, port) = redis_server(dir.path()).await;
        let url = format!("redis://127.0.0.1:{port}");
        let store = StoreConfig::redis(&url).with_key_prefix("bdd");
        let first = Running::start_on(dir, store.clone()).await;
        let second = first.peer(store).await;
        (first, Cluster { second, redis })
    }
}
