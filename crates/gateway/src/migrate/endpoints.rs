//! One finding per proxy endpoint, target endpoint and shared flow:
//! partially supported when the file holds an element, attribute or
//! target property that the loader and the runtime do not read. The
//! tables use the syntax of `gw_policies::supported`; update them in the
//! change that makes the gateway read something new.

use super::report::{Finding, Section, Status};
use gw_bundle::{Bundle, Document, Role};
use gw_core::Element;
use gw_policies::supported::unread_in;

/// Flows, steps and fault rules, shared by every endpoint.
const FLOWS: &[&str] = &[
    "PreFlow",
    "PreFlow@name",
    "Flows",
    "Flow",
    "Flow@name",
    "PostFlow",
    "PostFlow@name",
    "Request",
    "Response",
    "Step",
    "Name",
    "Condition",
    "FaultRules",
    "FaultRule",
    "FaultRule@name",
    "DefaultFaultRule",
    "DefaultFaultRule@name",
    "AlwaysEnforce",
    "Properties",
    "Property",
    "Property@name",
];

/// `VirtualHost` is accepted and unused, as on Apigee X: hosts come from
/// environment groups.
const PROXY_ENDPOINT: &[&str] = &[
    "PostClientFlow",
    "PostClientFlow@name",
    "HTTPProxyConnection",
    "BasePath",
    "VirtualHost",
    "RouteRule",
    "RouteRule@name",
    "TargetEndpoint",
    "URL",
];

const TARGET_ENDPOINT: &[&str] = &[
    "HTTPTargetConnection",
    "URL",
    "Path",
    "LoadBalancer",
    "Algorithm",
    "Server",
    "Server@name",
    "IsFallback",
    "Weight",
    "MaxFailures",
    "RetryEnabled",
    "ServerUnhealthyResponse",
    "ResponseCode",
    "HealthMonitor",
    "IsEnabled",
    "IntervalInSec",
    "HTTPMonitor",
    "TCPMonitor",
    "ConnectTimeoutInSec",
    "SocketReadTimeoutInSec",
    "Port",
    "Verb",
    "Header",
    "Header@name",
    "Payload",
    "IsSSL",
    "SuccessResponse",
    "LocalTargetConnection",
    "APIProxy",
    "ProxyEndpoint",
];

/// The `<HTTPTargetConnection>` properties the runtime applies.
const TARGET_PROPERTIES: &[&str] = &[
    "connect.timeout.millis",
    "io.timeout.millis",
    "success.codes",
    "target.copy.pathsuffix",
    "target.copy.queryparams",
];

fn unapplied_properties(endpoint: &Element) -> Vec<String> {
    let connection = endpoint.child("HTTPTargetConnection");
    let properties = connection.and_then(|c| c.child("Properties"));
    let all = properties
        .into_iter()
        .flat_map(|p| p.children_named("Property"));
    let names = all.filter_map(|p| p.attr("name"));
    let unknown = names.filter(|name| !TARGET_PROPERTIES.contains(name));
    unknown.map(|name| format!("property `{name}`")).collect()
}

fn ignored(doc: &Document) -> Vec<String> {
    let own = match doc.role {
        Role::ProxyEndpoint => PROXY_ENDPOINT,
        Role::TargetEndpoint => TARGET_ENDPOINT,
        _ => &[],
    };
    let reads: Vec<&'static str> = FLOWS.iter().chain(own).copied().collect();
    let mut found = unread_in(&doc.element, &reads);
    if doc.role == Role::TargetEndpoint {
        found.extend(unapplied_properties(&doc.element));
    }
    found
}

fn finding(bundle: &Bundle, doc: &Document) -> Finding {
    let root = format!("{}/", bundle.kind().dir());
    let ignored = ignored(doc);
    let status = match ignored.is_empty() {
        true => Status::Supported,
        false => Status::Partial,
    };
    let note = format!("not read by this gateway: {}", ignored.join(", "));
    Finding {
        section: Section::Endpoints,
        name: doc.path.trim_start_matches(&root).to_string(),
        label: label(doc),
        file: doc.path.clone(),
        status,
        notes: (status == Status::Partial)
            .then_some(note)
            .into_iter()
            .collect(),
    }
}

fn label(doc: &Document) -> String {
    let name = doc.element.attr("name").unwrap_or_default();
    format!("{} `{name}`", doc.element.name)
}

pub fn findings(bundle: &Bundle) -> Vec<Finding> {
    let roles = [Role::ProxyEndpoint, Role::TargetEndpoint, Role::SharedFlow];
    let docs = roles.into_iter().flat_map(|role| bundle.documents_of(role));
    docs.map(|doc| finding(bundle, doc)).collect()
}
