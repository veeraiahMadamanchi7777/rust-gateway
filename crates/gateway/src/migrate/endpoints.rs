//! One finding per proxy endpoint, target endpoint and shared flow:
//! partially supported when the file holds an element, attribute or
//! target property that the loader and the runtime do not read (the
//! tables are in `endpoint_tables.rs`), unsupported when the runtime
//! refuses a target's `<Authentication>`.

use super::endpoint_tables::{
    FLOWS, PROXY_ENDPOINT, PROXY_UNAPPLIED, TARGET_ENDPOINT, TARGET_PROPERTIES,
};
use super::report::{Finding, Section, Status};
use gw_bundle::{Bundle, Document, Role};
use gw_core::Element;
use gw_domain::sigv4::AwsSigV4;
use gw_policies::supported::unread_in;

fn property_names<'a>(endpoint: &'a Element, parent: &str) -> impl Iterator<Item = &'a str> {
    let connection = endpoint.child(parent);
    let properties = connection.and_then(|c| c.child("Properties"));
    let all = properties
        .into_iter()
        .flat_map(|p| p.children_named("Property"));
    all.filter_map(|p| p.attr("name"))
}

fn unapplied_properties(endpoint: &Element, role: Role) -> Vec<String> {
    let names: Vec<&str> = match role {
        Role::ProxyEndpoint => property_names(endpoint, "HTTPProxyConnection")
            .filter(|name| PROXY_UNAPPLIED.contains(name))
            .collect(),
        _ => property_names(endpoint, "HTTPTargetConnection")
            .filter(|name| !TARGET_PROPERTIES.contains(name))
            .collect(),
    };
    let named = names.iter().map(|name| format!("property `{name}`"));
    named.collect()
}

fn ignored(doc: &Document) -> Vec<String> {
    let own = match doc.role {
        Role::ProxyEndpoint => PROXY_ENDPOINT,
        Role::TargetEndpoint => TARGET_ENDPOINT,
        _ => &[],
    };
    let reads: Vec<&'static str> = FLOWS.iter().chain(own).copied().collect();
    let mut found = unread_in(&doc.element, &reads);
    if doc.role != Role::SharedFlow {
        found.extend(unapplied_properties(&doc.element, doc.role));
    }
    found
}

/// Why a target endpoint cannot be deployed: an `<Authentication>` the
/// runtime refuses (Google tokens, or an incomplete `<AwsSigV4>`).
fn refused(doc: &Document) -> Option<String> {
    let connection = doc.element.child("HTTPTargetConnection");
    let authentication = connection.and_then(|c| c.child("Authentication"))?;
    AwsSigV4::parse_authentication(authentication).err()
}

fn finding(bundle: &Bundle, doc: &Document) -> Finding {
    let root = format!("{}/", bundle.kind().dir());
    let ignored = ignored(doc);
    let (status, notes) = match (refused(doc), ignored.is_empty()) {
        (Some(reason), _) => (Status::Unsupported, vec![reason]),
        (None, true) => (Status::Supported, Vec::new()),
        (None, false) => {
            let note = format!("not read by this gateway: {}", ignored.join(", "));
            (Status::Partial, vec![note])
        }
    };
    Finding {
        section: Section::Endpoints,
        name: doc.path.trim_start_matches(&root).to_string(),
        label: label(doc),
        file: doc.path.clone(),
        status,
        notes,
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
