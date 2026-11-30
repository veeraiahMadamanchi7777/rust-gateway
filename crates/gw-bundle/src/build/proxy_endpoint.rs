use super::steps::{condition, scoped};
use super::{fault, flow, Res};
use crate::model::{ProxyEndpoint, RouteRule, RouteTarget};
use gw_core::Element;
use std::collections::BTreeMap;

/// A `<ProxyEndpoint>` file from `apiproxy/proxies/`.
pub fn build(el: &Element) -> Res<ProxyEndpoint> {
    scoped(el, parts(el))
}

fn parts(el: &Element) -> Res<ProxyEndpoint> {
    let connection = el.child("HTTPProxyConnection");
    let base_path = connection.and_then(|c| c.child_text("BasePath"));
    Ok(ProxyEndpoint {
        name: el.attr("name").unwrap_or_default().to_string(),
        base_path: base_path.unwrap_or_default().to_string(),
        pre_flow: flow::named(el, "PreFlow")?,
        flows: flow::conditional(el)?,
        post_flow: flow::named(el, "PostFlow")?,
        post_client_flow: flow::named(el, "PostClientFlow")?,
        fault_rules: fault::fault_rules(el)?,
        default_fault_rule: fault::default_fault_rule(el)?,
        route_rules: el
            .children_named("RouteRule")
            .map(route_rule)
            .collect::<Res<_>>()?,
        properties: connection.map(properties).unwrap_or_default(),
    })
}

fn route_rule(el: &Element) -> Res<RouteRule> {
    let target = match (el.child_text("TargetEndpoint"), el.child_text("URL")) {
        (Some(name), _) => RouteTarget::Endpoint(name.to_string()),
        (None, Some(url)) => RouteTarget::Url(url.to_string()),
        (None, None) => RouteTarget::Null,
    };
    Ok(RouteRule {
        name: el.attr("name").unwrap_or_default().to_string(),
        condition: condition(el)?,
        target,
    })
}

/// `<Properties><Property name="...">value</Property></Properties>`.
fn properties(connection: &Element) -> BTreeMap<String, String> {
    connection
        .children_named("Properties")
        .flat_map(|properties| properties.children_named("Property"))
        .filter_map(|p| Some((p.attr("name")?.to_string(), p.text.clone())))
        .collect()
}
