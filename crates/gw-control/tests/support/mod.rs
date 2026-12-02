//! Writes control-plane records the way the management API does.
#![allow(dead_code)]

use gw_control::records::*;
use gw_control::StoreLoader;
use gw_core::ports::EntityKey;
use gw_core::ports::{EntityKind, Expected, Scope};
use gw_testkit::TestServices;
use serde::Serialize;
use std::path::Path;
use std::sync::Arc;

pub const ORG: &str = "acme";

pub struct Control {
    pub test: TestServices,
}

pub fn example(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}

impl Control {
    pub fn new() -> Self {
        Control {
            test: TestServices::for_env(ORG, "test"),
        }
    }

    pub fn loader(&self) -> Arc<StoreLoader> {
        let stores = &self.test.stores;
        Arc::new(StoreLoader::new(
            ORG,
            stores.entities.clone(),
            stores.blobs.clone(),
        ))
    }

    pub async fn put<T: Serialize>(&self, key: EntityKey, body: &T) {
        let body = serde_json::to_value(body).unwrap();
        let store = &self.test.stores.entities;
        store.put(&key, body, Expected::Any).await.unwrap();
    }

    pub async fn environment(&self, env: &str) {
        let record = Environment {
            name: env.into(),
            ..Default::default()
        };
        self.put(org_key(ORG, EntityKind::Environment, env), &record)
            .await;
    }

    pub async fn group(&self, group: &str, hostnames: &[&str], envs: &[&str]) {
        let hostnames = hostnames.iter().map(|h| h.to_string()).collect();
        let record = EnvGroup {
            name: group.into(),
            hostnames,
            ..Default::default()
        };
        self.put(org_key(ORG, EntityKind::EnvGroup, group), &record)
            .await;
        for env in envs {
            let attachment = Attachment {
                name: env.to_string(),
                environment: env.to_string(),
                envgroup: group.into(),
                ..Default::default()
            };
            let name = Attachment::record_name(group, env);
            self.put(
                org_key(ORG, EntityKind::EnvGroupAttachment, &name),
                &attachment,
            )
            .await;
        }
    }

    /// Store a bundle directory as revision `rev` of `name`.
    pub async fn import(&self, kind: BundleType, name: &str, rev: &str, dir: &str) {
        let zip = gw_bundle::zip_directory(example(dir)).unwrap();
        let blob = kind.blob_key(ORG, name, rev);
        self.test.stores.blobs.put(&blob, zip).await.unwrap();
        let record = Revision {
            name: name.into(),
            revision: rev.into(),
            bundle: blob,
            ..Default::default()
        };
        let key = EntityKey::new(ORG, Scope::Proxy(name.into()), kind.revision_kind(), rev);
        self.put(key, &record).await;
    }

    pub async fn deploy(&self, env: &str, kind: BundleType, name: &str, rev: &str) {
        let record = Deployment {
            environment: env.into(),
            api_proxy: name.into(),
            revision: rev.into(),
            ..Default::default()
        };
        let record_name = Deployment::record_name(kind, name);
        self.put(
            env_key(ORG, env, EntityKind::Deployment, &record_name),
            &record,
        )
        .await;
    }

    pub async fn hook(&self, env: &str, point: &str, shared_flow: &str) {
        let record = FlowHook {
            flow_hook_point: point.into(),
            shared_flow: shared_flow.into(),
            ..Default::default()
        };
        self.put(env_key(ORG, env, EntityKind::FlowHook, point), &record)
            .await;
    }
}

impl Control {
    pub async fn target_server(&self, env: &str, name: &str, port: u16) {
        let body = serde_json::json!({"name": name, "host": "127.0.0.1", "port": port});
        self.put(env_key(ORG, env, EntityKind::TargetServer, name), &body)
            .await;
    }

    /// A deployment builder with every policy, on this fixture's stores.
    pub fn builder(&self) -> Arc<gw_runtime::DeploymentBuilder> {
        let mut registry = gw_core::PolicyRegistry::default();
        gw_policies::register_all(&mut registry);
        let stores = &self.test.stores;
        let ports = gw_runtime::Ports {
            entities: stores.entities.clone(),
            counters: stores.counters.clone(),
            local: gw_store::local_state(self.test.clock.clone()),
            cache: stores.cache.clone(),
            tokens: stores.tokens.clone(),
            clock: self.test.clock.clone(),
            http: Arc::new(gw_runtime::HyperClient::new()),
        };
        Arc::new(
            gw_runtime::DeploymentBuilder::new(registry, ports)
                .with_response_hook(Arc::new(gw_kit::apply_cors_response_headers)),
        )
    }
}
