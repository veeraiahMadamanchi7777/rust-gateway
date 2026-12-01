//! One gateway instance wired exactly as `rust-gateway run` wires it, with
//! file (or Redis) stores in a temporary directory, a mock backend, and
//! helpers that drive it over real HTTP.

use gateway::client::{ok, MgmtClient, Target};
use gateway::{GatewayConfig, Instance};
use gw_store::StoreConfig;
use gw_testkit::MockBackend;
use reqwest::Method;
use serde_json::{json, Value};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const ORG: &str = "acme";
pub const TOKEN: &str = "e2e-admin-token";

pub struct Gw {
    pub instance: Instance,
    pub mgmt: MgmtClient,
    pub dir: tempfile::TempDir,
    http: reqwest::Client,
}

pub fn example(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}

pub fn config(store: StoreConfig) -> GatewayConfig {
    let yaml = format!(
        "organization: {ORG}\ntraffic: {{listen: '127.0.0.1:0'}}\n\
         management: {{listen: '127.0.0.1:0', admin_token: {TOKEN}}}\n\
         environments: [test]\n\
         env_groups: [{{name: default, hostnames: [127.0.0.1, localhost], environments: [test]}}]\n"
    );
    let mut config = GatewayConfig::parse(&yaml).unwrap();
    config.store = store;
    config
}

impl Gw {
    /// A gateway on file stores in a new temporary directory.
    pub async fn start() -> Gw {
        let dir = tempfile::tempdir().unwrap();
        let store = StoreConfig::file(dir.path().join("data"));
        Gw::start_with(store, dir).await
    }

    pub async fn start_with(store: StoreConfig, dir: tempfile::TempDir) -> Gw {
        let instance = Instance::start(&config(store)).await.unwrap();
        let mgmt = MgmtClient::new(&self::target(&instance));
        Gw {
            instance,
            mgmt,
            dir,
            http: reqwest::Client::new(),
        }
    }

    pub fn target(&self) -> Target {
        target(&self.instance)
    }

    /// A call to the API traffic port.
    pub async fn get(&self, path_and_query: &str) -> reqwest::Response {
        let url = format!("http://{}{path_and_query}", self.instance.traffic);
        self.http.get(url).send().await.unwrap()
    }

    /// A management call that must succeed.
    pub async fn admin(&self, method: Method, path: &str, body: Option<Value>) -> Value {
        let reply = self.mgmt.call(method, path, body.as_ref()).await.unwrap();
        ok(path, reply).unwrap()
    }
}

pub fn target(instance: &Instance) -> Target {
    Target {
        url: format!("http://{}", instance.management),
        org: ORG.into(),
        token: TOKEN.into(),
    }
}

/// Retry `check` until it holds, for changes that travel through the feed.
pub async fn eventually<F, Fut>(mut check: F) -> bool
where
    F: FnMut() -> Fut,
    Fut: Future<Output = bool>,
{
    for _ in 0..100 {
        if check().await {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    false
}

/// The three target servers of the weatherapi example, all pointing at
/// `backend`.
pub async fn target_servers(gw: &Gw, backend: &MockBackend) {
    for name in [
        "weather-backend-1",
        "weather-backend-2",
        "weather-backend-dr",
    ] {
        let body = json!({"name": name, "host": "127.0.0.1", "port": backend.addr().port(), "isEnabled": true});
        gw.admin(Method::POST, "/environments/test/targetservers", Some(body))
            .await;
    }
}

/// Deploy a bundle directory with the `deploy` command's code.
pub async fn deploy(gw: &Gw, path: PathBuf) -> String {
    let args = gateway::deploy::Args {
        path,
        env: "test".into(),
        name: None,
        config: None,
        profile: None,
        target: gw.target(),
    };
    gateway::deploy::deploy(&args).await.unwrap()
}

/// A product allowing `quota` calls a minute on weatherapi, a developer,
/// an app on the product; returns the app's key.
pub async fn consumer(gw: &Gw, quota: u32) -> String {
    let product = json!({"name": "weather-basic", "environments": ["test"], "proxies": ["weatherapi"],
        "apiResources": ["/**"], "quota": quota.to_string(), "quotaInterval": "1", "quotaTimeUnit": "minute"});
    gw.admin(Method::POST, "/apiproducts", Some(product)).await;
    let developer =
        json!({"email": "ada@example.com", "firstName": "Ada", "lastName": "L", "userName": "ada"});
    gw.admin(Method::POST, "/developers", Some(developer)).await;
    let app = json!({"name": "weather-app", "apiProducts": ["weather-basic"]});
    let app = gw
        .admin(Method::POST, "/developers/ada@example.com/apps", Some(app))
        .await;
    app["credentials"][0]["consumerKey"]
        .as_str()
        .unwrap()
        .to_string()
}

/// Write the weatherapi example to a zip file and return its path.
pub fn weather_zip(dir: &Path) -> PathBuf {
    let path = dir.join("weatherapi.zip");
    std::fs::write(
        &path,
        gw_bundle::zip_directory(example("weatherapi")).unwrap(),
    )
    .unwrap();
    path
}
