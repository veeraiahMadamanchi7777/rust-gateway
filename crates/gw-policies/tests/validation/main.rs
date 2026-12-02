//! Validation policies, tested at the policy boundary. Expected values come
//! from Apigee's OASValidation page; the scenarios in
//! `crates/gateway/tests/features/oas_validation*.feature` cover the rest.

#[path = "../common/mod.rs"]
mod common;

mod oas_policy;
mod oas_schema;

use common::{xml, World};
use gw_core::{ConfigError, Message, MessageContext, Policy, PolicyDef, PolicyRegistry};
use std::collections::BTreeMap;
use std::sync::Arc;

/// An OASValidation policy over the given `resources/` files.
pub fn oas(config: &str, files: &[(&str, &str)]) -> Result<Arc<dyn Policy>, ConfigError> {
    let mut registry = PolicyRegistry::default();
    gw_policies::validation::register(&mut registry);
    let mut def = PolicyDef::from_element(xml(config))?;
    let resources: BTreeMap<String, Vec<u8>> = files
        .iter()
        .map(|(path, text)| (path.to_string(), text.as_bytes().to_vec()))
        .collect();
    def.resources = Arc::new(resources);
    registry.build(&def)
}

/// A JSON request for `path` below the base path.
pub fn json_request(world: &World, verb: &str, path: &str, body: &str) -> MessageContext {
    let mut request = Message::request(verb, &format!("/v1{path}"));
    request.headers.set("Content-Type", "application/json");
    request.body = body.as_bytes().to_vec();
    let mut ctx = world.ctx(request);
    ctx.set("proxy.pathsuffix", path);
    ctx
}
