//! One gateway wired as `rust-gateway run` wires it (`gateway::Instance`),
//! on random ports with file stores in a temporary directory, plus the
//! mock backend, the scenario's clock and helpers that drive both ports
//! over real HTTP.

use crate::capture::CaptureLog;
use crate::reply::Reply;
use crate::reroute::Reroute;
use gateway::client::{MgmtClient, Target};
use gateway::{GatewayConfig, Instance, Observability, Wiring};
use gw_store::StoreConfig;
use gw_testkit::{FakeClock, MockBackend};
use reqwest::Method;
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

pub const ORG: &str = "acme";
pub const TOKEN: &str = "bdd-admin-token";

/// A path written in a feature file, relative to the repository root.
pub fn repo_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
}

pub struct Running {
    pub instance: Instance,
    pub mgmt: MgmtClient,
    pub backend: MockBackend,
    /// Starts at the real time and moves only when a step moves it.
    pub clock: Arc<FakeClock>,
    pub route: Arc<Reroute>,
    pub dir: tempfile::TempDir,
    /// What the gateway wrote to its log: one analytics record per request.
    pub log: Arc<CaptureLog>,
    http: reqwest::Client,
}

pub(crate) fn config(store: StoreConfig) -> GatewayConfig {
    let yaml = format!(
        "organization: {ORG}\ntraffic: {{listen: '127.0.0.1:0'}}\n\
         management: {{listen: '127.0.0.1:0', admin_token: {TOKEN}}}\n\
         environments: [test]\nanalytics_log: true\n\
         env_groups: [{{name: default, hostnames: [127.0.0.1, localhost], environments: [test]}}]\n"
    );
    let mut config = GatewayConfig::parse(&yaml).expect("the harness configuration");
    config.store = store;
    config
}

/// A local address nothing listens on.
async fn dead_address() -> SocketAddr {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await;
    listener
        .expect("a local port")
        .local_addr()
        .expect("its address")
}

impl Running {
    pub async fn start() -> Running {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let store = StoreConfig::file(dir.path().join("data"));
        Running::start_on(dir, store).await
    }

    /// As [`start`](Self::start), with the access log written to the same
    /// log as the analytics records.
    pub async fn start_with_access_log() -> Running {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let store = StoreConfig::file(dir.path().join("data"));
        Running::start_configured(dir, store, true).await
    }

    /// As [`start`](Self::start), on the stores the caller chooses.
    pub async fn start_on(dir: tempfile::TempDir, store: StoreConfig) -> Running {
        Running::start_configured(dir, store, false).await
    }

    async fn start_configured(dir: tempfile::TempDir, store: StoreConfig, access: bool) -> Running {
        let backend = MockBackend::start().await;
        let clock = Arc::new(FakeClock::at(SystemTime::now()));
        let route = Arc::new(Reroute::new(backend.addr(), dead_address().await));
        let wiring = Wiring {
            clock: clock.clone(),
            http: route.clone(),
        };
        let log = Arc::new(CaptureLog::default());
        let observe = Observability::new(log.clone());
        let mut config = config(store);
        config.access_log = access;
        let started = Instance::start_observed(&config, wiring, observe).await;
        let instance = started.expect("the gateway starts");
        let mgmt = MgmtClient::new(&target(&instance));
        Running {
            instance,
            mgmt,
            backend,
            clock,
            route,
            dir,
            log,
            http: reqwest::Client::new(),
        }
    }

    /// Another gateway instance on `store`, sharing this one's clock and
    /// mock backend.
    pub async fn peer(&self, store: StoreConfig) -> Instance {
        let wiring = Wiring {
            clock: self.clock.clone(),
            http: self.route.clone(),
        };
        let observe = Observability::new(Arc::new(CaptureLog::default()));
        let started = Instance::start_observed(&config(store), wiring, observe).await;
        started.expect("the second gateway starts")
    }

    pub fn target(&self) -> Target {
        target(&self.instance)
    }

    /// A management call, relative to `/v1/organizations/acme`. After a
    /// change, waits until the gateway serves it.
    pub async fn admin(&self, method: Method, path: &str, body: Option<&Value>) -> (u16, Value) {
        let changes = method != Method::GET;
        let reply = self.mgmt.call(method, path, body).await;
        if changes {
            self.instance.progress.settle().await;
        }
        reply.expect("the management API answers")
    }

    /// Create `env` and attach it to the default environment group, when
    /// it is not there yet.
    pub async fn ensure_environment(&self, env: &str) {
        let (status, _) = self
            .admin(Method::GET, &format!("/environments/{env}"), None)
            .await;
        if status == 200 {
            return;
        }
        let body = json!({"name": env});
        self.admin(Method::POST, "/environments", Some(&body)).await;
        let attach = json!({"environment": env});
        let path = "/envgroups/default/attachments";
        self.admin(Method::POST, path, Some(&attach)).await;
    }

    /// A call to the traffic port.
    pub async fn send(
        &self,
        verb: &str,
        path: &str,
        headers: &[(String, String)],
        body: Option<&str>,
    ) -> Reply {
        self.send_to(self.instance.traffic, verb, path, headers, body)
            .await
    }

    /// A call to the traffic port of any instance.
    pub async fn send_to(
        &self,
        traffic: SocketAddr,
        verb: &str,
        path: &str,
        headers: &[(String, String)],
        body: Option<&str>,
    ) -> Reply {
        let method = Method::from_bytes(verb.as_bytes()).expect("an HTTP verb");
        let url = format!("http://{traffic}{path}");
        let mut request = self.http.request(method, url);
        for (name, value) in headers {
            request = request.header(name, value);
        }
        if let Some(body) = body {
            request = request.body(body.to_string());
        }
        Reply::read(request.send().await.expect("the gateway answers")).await
    }
}

pub(crate) fn target(instance: &Instance) -> Target {
    Target {
        url: format!("http://{}", instance.management),
        org: ORG.into(),
        token: TOKEN.into(),
    }
}
