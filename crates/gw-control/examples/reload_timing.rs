//! Measures how long one change takes to reach service with many proxies
//! deployed: `cargo run --release -p gw-control --example reload_timing`
//! (`-- 500` for another proxy count). Records are in file stores, as on
//! a single instance. The loader is wrapped in the metrics' `CountedLoader`,
//! as `rust-gateway run` wires it.

use gw_bundle::{BundleSource, DirSource};
use gw_control::records::*;
use gw_control::StoreLoader;
use gw_core::ports::{Change, EntityKey, EntityKind, Expected, Scope, SystemClock};
use gw_runtime::{DeploymentBuilder, FeedSubscriber, HyperClient, Ports};
use serde::Serialize;
use std::sync::Arc;
use std::time::Instant;

const ORG: &str = "acme";

struct Bench {
    stores: gw_store::Stores,
}

impl Bench {
    async fn put<T: Serialize>(&self, key: &EntityKey, body: &T) -> Change {
        let body = serde_json::to_value(body).expect("a record");
        let put = self.stores.entities.put(key, body, Expected::Any).await;
        Change::Put {
            key: key.clone(),
            version: put.expect("the store accepts the record"),
        }
    }

    /// The weather example under its own name and base path.
    async fn import(&self, name: &str, rev: &str) {
        let example = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/weatherapi");
        let mut raw = DirSource::new(example).read().expect("the example");
        let endpoint = raw
            .files
            .get_mut("proxies/default.xml")
            .expect("an endpoint");
        let text = String::from_utf8_lossy(endpoint).replace("/v1/weather", &format!("/{name}"));
        *endpoint = text.into_bytes();
        let zip = gw_bundle::zip_bundle(&raw).expect("a zip");
        let blob = BundleType::Proxy.blob_key(ORG, name, rev);
        self.stores.blobs.put(&blob, zip).await.expect("the blob");
        let record = Revision {
            name: name.into(),
            revision: rev.into(),
            bundle: blob,
            ..Default::default()
        };
        let scope = Scope::Proxy(name.into());
        let key = EntityKey::new(ORG, scope, EntityKind::ProxyRevision, rev);
        self.put(&key, &record).await;
    }

    async fn deploy(&self, name: &str, rev: &str) -> Change {
        let record = Deployment {
            environment: "test".into(),
            api_proxy: name.into(),
            revision: rev.into(),
            ..Default::default()
        };
        let name = Deployment::record_name(BundleType::Proxy, name);
        let key = env_key(ORG, "test", EntityKind::Deployment, &name);
        self.put(&key, &record).await
    }

    async fn target_server(&self, name: &str, port: u16) -> Change {
        let body = serde_json::json!({"name": name, "host": "127.0.0.1", "port": port});
        let key = env_key(ORG, "test", EntityKind::TargetServer, name);
        self.put(&key, &body).await
    }

    async fn seed(&self, proxies: usize) {
        let env = Environment {
            name: "test".into(),
            ..Default::default()
        };
        self.put(&org_key(ORG, EntityKind::Environment, "test"), &env)
            .await;
        for server in [
            "weather-backend-1",
            "weather-backend-2",
            "weather-backend-dr",
        ] {
            self.target_server(server, 9).await;
        }
        for index in 0..proxies {
            let name = format!("proxy-{index}");
            self.import(&name, "1").await;
            self.deploy(&name, "1").await;
        }
        self.import("proxy-0", "2").await;
    }

    fn builder(&self) -> Arc<DeploymentBuilder> {
        let mut registry = gw_core::PolicyRegistry::default();
        gw_policies::register_all(&mut registry);
        let ports = Ports {
            entities: self.stores.entities.clone(),
            counters: self.stores.counters.clone(),
            local: gw_store::local_state(Arc::new(SystemClock)),
            cache: self.stores.cache.clone(),
            tokens: self.stores.tokens.clone(),
            clock: Arc::new(SystemClock),
            http: Arc::new(HyperClient::new()),
        };
        Arc::new(
            DeploymentBuilder::new(registry, ports)
                .with_response_hook(Arc::new(gw_kit::apply_cors_response_headers)),
        )
    }
}

async fn timed(subscriber: &mut FeedSubscriber, what: &str, change: Change) {
    let started = Instant::now();
    subscriber
        .on_change(&change)
        .await
        .expect("the change applies");
    println!(
        "{what:<34}{:>8.1} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
}

#[tokio::main]
async fn main() {
    let proxies = std::env::args().nth(1).and_then(|n| n.parse().ok());
    let proxies: usize = proxies.unwrap_or(200);
    let dir = tempfile::tempdir().expect("a temporary directory");
    let config = gw_store::StoreConfig::file(dir.path());
    let stores = config.build(Arc::new(SystemClock)).await.expect("stores");
    let bench = Bench { stores };
    bench.seed(proxies).await;
    let (entities, blobs) = (bench.stores.entities.clone(), bench.stores.blobs.clone());
    let loader = Arc::new(StoreLoader::new(ORG, entities, blobs));
    let metrics = Arc::new(gw_runtime::observe::Metrics::default());
    let loader = Arc::new(gw_runtime::observe::metrics::CountedLoader::new(
        loader, metrics,
    ));
    let started = Instant::now();
    let subscriber = FeedSubscriber::bootstrap(loader, bench.builder()).await;
    let mut subscriber = subscriber.expect("the first snapshot");
    let first = started.elapsed().as_secs_f64() * 1000.0;
    println!(
        "{proxies} proxies deployed\n{:<34}{first:>8.1} ms",
        "first snapshot"
    );
    for rev in ["2", "1", "2"] {
        let change = bench.deploy("proxy-0", rev).await;
        timed(&mut subscriber, "redeploy one proxy", change).await;
    }
    let change = bench.target_server("weather-backend-1", 10).await;
    timed(&mut subscriber, "change one target server", change).await;
    let hook = FlowHook::default();
    let key = env_key(ORG, "test", EntityKind::FlowHook, "PreProxyFlowHook");
    let change = bench.put(&key, &hook).await;
    timed(&mut subscriber, "change one flow hook", change).await;
}
