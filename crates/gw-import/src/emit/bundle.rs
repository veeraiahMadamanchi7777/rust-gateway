//! A bundle's files: the descriptor, the endpoints or shared flows, and
//! one file per policy, laid out as Apigee's tooling lays them out.

use super::Files;
use crate::node::{leaf, Node};

fn list(into: &mut Node, outer: &str, inner: &str, names: &[String]) {
    let node = into.child(outer);
    for name in names {
        node.push(leaf(inner, name));
    }
}

fn policy_names(policies: &[Node]) -> Vec<String> {
    let mut names: Vec<String> = policies.iter().map(policy_name).collect();
    names.sort();
    names
}

/// A policy's or an endpoint's `name` attribute.
pub fn policy_name(node: &Node) -> String {
    node.attribute("name").unwrap_or_default().to_string()
}

fn names_of(nodes: &[Node]) -> Vec<String> {
    nodes.iter().map(policy_name).collect()
}

fn write(files: &mut Files, root: &str, folder: &str, nodes: &[Node]) {
    for node in nodes {
        let name = policy_name(node);
        files.insert(format!("{root}/{folder}/{name}.xml"), node.to_xml());
    }
}

/// The parts of one API proxy bundle.
pub struct Proxy<'a> {
    pub name: &'a str,
    pub description: &'a str,
    pub proxies: Vec<Node>,
    pub targets: Vec<Node>,
    pub policies: Vec<Node>,
}

/// `<name>/apiproxy/...`
pub fn proxy_bundle(proxy: Proxy, files: &mut Files) {
    let root = format!("{}/apiproxy", proxy.name);
    let mut descriptor = Node::new("APIProxy");
    descriptor.attr("revision", "1").attr("name", proxy.name);
    descriptor.push(leaf("DisplayName", proxy.name));
    descriptor.push(leaf("Description", proxy.description));
    list(
        &mut descriptor,
        "Policies",
        "Policy",
        &policy_names(&proxy.policies),
    );
    let proxies = names_of(&proxy.proxies);
    list(&mut descriptor, "ProxyEndpoints", "ProxyEndpoint", &proxies);
    let targets = names_of(&proxy.targets);
    list(
        &mut descriptor,
        "TargetEndpoints",
        "TargetEndpoint",
        &targets,
    );
    descriptor.child("Resources");
    files.insert(format!("{root}/{}.xml", proxy.name), descriptor.to_xml());
    write(files, &root, "proxies", &proxy.proxies);
    write(files, &root, "targets", &proxy.targets);
    write(files, &root, "policies", &proxy.policies);
}

/// `<name>/sharedflowbundle/...` with one shared flow, `default`.
pub fn shared_flow_bundle(name: &str, flow: Node, policies: Vec<Node>, files: &mut Files) {
    let root = format!("{name}/sharedflowbundle");
    let mut descriptor = Node::new("SharedFlowBundle");
    descriptor.attr("revision", "1").attr("name", name);
    descriptor.push(leaf("DisplayName", name));
    list(
        &mut descriptor,
        "Policies",
        "Policy",
        &policy_names(&policies),
    );
    descriptor.child("Resources");
    list(
        &mut descriptor,
        "SharedFlows",
        "SharedFlow",
        &["default".into()],
    );
    descriptor.push(leaf("subType", "SharedFlow"));
    files.insert(format!("{root}/{name}.xml"), descriptor.to_xml());
    write(files, &root, "sharedflows", &[flow]);
    write(files, &root, "policies", &policies);
}
