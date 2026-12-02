//! Helpers shared by the mediation and extension policy tests: XML to
//! `Element`, policy construction through the registry, and fake services.
#![allow(dead_code)]

pub mod fakes;
mod unused;

use gw_core::{
    ConfigError, Element, Message, MessageContext, Policy, PolicyDef, PolicyRegistry, Variables,
};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Parse XML text into the element tree the bundle loader produces.
pub fn parse_xml(xml: &str) -> Element {
    let doc = roxmltree::Document::parse(xml).expect("fixture is valid XML");
    convert(doc.root_element())
}

fn convert(node: roxmltree::Node) -> Element {
    let text: String = node
        .children()
        .filter(|c| c.is_text())
        .filter_map(|c| c.text())
        .collect();
    Element {
        name: node.tag_name().name().to_string(),
        attrs: node
            .attributes()
            .map(|a| (a.name().to_string(), a.value().to_string()))
            .collect(),
        text: text.trim().to_string(),
        children: node
            .children()
            .filter(|c| c.is_element())
            .map(convert)
            .collect(),
        ..Default::default()
    }
}

/// The text of `tests/fixtures/<path>`.
pub fn fixture(path: &str) -> String {
    let full = format!("{}/tests/fixtures/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&full).unwrap_or_else(|e| panic!("{full}: {e}"))
}

fn registry() -> PolicyRegistry {
    let mut registry = PolicyRegistry::default();
    gw_policies::mediation::register(&mut registry);
    gw_policies::extension::register(&mut registry);
    registry
}

pub fn try_build_with(
    xml: &str,
    resources: &[(&str, &str)],
) -> Result<Arc<dyn Policy>, ConfigError> {
    let mut def = PolicyDef::from_element(parse_xml(xml))?;
    let files: BTreeMap<String, Vec<u8>> = resources
        .iter()
        .map(|(path, text)| (path.to_string(), text.as_bytes().to_vec()))
        .collect();
    def.resources = Arc::new(files);
    registry().build(&def)
}

pub fn try_build(xml: &str) -> Result<Arc<dyn Policy>, ConfigError> {
    try_build_with(xml, &[])
}

/// Build the policy in a fixture file.
pub fn policy(path: &str) -> Arc<dyn Policy> {
    try_build(&fixture(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The config error a fixture is rejected with.
pub fn config_error(path: &str) -> String {
    match try_build(&fixture(path)) {
        Ok(_) => panic!("{path} should be rejected"),
        Err(e) => e.to_string(),
    }
}

/// A GET request with a query parameter, two headers and no body.
pub fn request() -> Message {
    let mut m = Message::request("GET", "/v1/weather/forecast");
    m.query.push(("apikey".into(), "abc".into()));
    m.headers.set("Accept", "application/json");
    m.headers.set("User-Agent", "curl/8");
    m
}

pub fn ctx() -> MessageContext {
    MessageContext::new(request())
}

/// A context in the response flow with a 200 JSON response.
pub fn response_ctx(body: &str) -> MessageContext {
    let mut ctx = ctx();
    ctx.in_response = true;
    ctx.set_response(Message::response(200));
    ctx.response_mut()
        .headers
        .set("Content-Type", "application/json");
    ctx.response_mut().body = body.as_bytes().to_vec();
    ctx
}

/// A variable as text, or `None` when unset.
pub fn var(ctx: &MessageContext, name: &str) -> Option<String> {
    ctx.get(name).map(|v| v.to_string())
}
