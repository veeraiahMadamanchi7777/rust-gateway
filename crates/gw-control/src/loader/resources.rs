//! Environment resource files. A policy resolves a resource name from the
//! API proxy revision first, then the environment (Apigee's "resource
//! name resolution"), so each policy sees the environment's files
//! overlaid with its bundle's own.

use super::StoreLoader;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use gw_bundle::Resources;
use gw_core::ports::{EntityKind, Scope};
use gw_core::PolicyDef;
use gw_runtime::{EnvironmentSpec, LoadError};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The environment's files overlaid with the bundle's own.
fn overlay(env: &Resources, own: &Resources) -> Resources {
    if env.is_empty() {
        return own.clone();
    }
    let mut merged = (**env).clone();
    merged.extend(own.iter().map(|(k, v)| (k.clone(), v.clone())));
    Arc::new(merged)
}

fn attach_to(policies: &mut BTreeMap<String, PolicyDef>, merged: &Resources) {
    for def in policies.values_mut() {
        def.resources = merged.clone();
    }
}

/// Give the bundle `name` of `env` the environment's resource files.
pub(crate) fn attach_one(env: &mut EnvironmentSpec, name: &str) {
    let files = env.resources.clone();
    for proxy in env.proxies.iter_mut().filter(|p| p.name == name) {
        attach_to(&mut proxy.policies, &overlay(&files, &proxy.resources));
    }
    for flow in env.shared_flows.iter_mut().filter(|f| f.name == name) {
        attach_to(&mut flow.policies, &overlay(&files, &flow.resources));
    }
}

/// Give every bundle of `env` the environment's resource files.
pub(crate) fn attach_all(env: &mut EnvironmentSpec) {
    let names: Vec<String> = env.proxies.iter().map(|p| p.name.clone()).collect();
    let flows = env.shared_flows.iter().map(|f| f.name.clone());
    for name in names.into_iter().chain(flows.collect::<Vec<_>>()) {
        attach_one(env, &name);
    }
}

/// `type/name` and the bytes of one stored resource file record.
fn file(record: &Value) -> Option<(String, Vec<u8>)> {
    let (kind, name) = (record["type"].as_str()?, record["name"].as_str()?);
    let bytes = STANDARD.decode(record["data"].as_str()?).ok()?;
    Some((format!("{kind}/{name}"), bytes))
}

impl StoreLoader {
    /// The resource files stored in the environment `env`.
    pub(crate) async fn env_resources(&self, env: &str) -> Result<Resources, LoadError> {
        let scope = Scope::Environment(env.to_string());
        let records = self.list::<Value>(&scope, EntityKind::ResourceFile).await?;
        let files = records.iter().filter_map(|(_, record)| file(record));
        Ok(Arc::new(files.collect()))
    }
}
