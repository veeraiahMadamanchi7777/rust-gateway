use super::steps::scoped;
use super::{fault, flow, Res};
use crate::model::{TargetConnection, TargetEndpoint};
use gw_core::Element;

/// A `<TargetEndpoint>` file from `apiproxy/targets/`.
pub fn build(el: &Element) -> Res<TargetEndpoint> {
    scoped(el, parts(el))
}

fn parts(el: &Element) -> Res<TargetEndpoint> {
    Ok(TargetEndpoint {
        name: el.attr("name").unwrap_or_default().to_string(),
        pre_flow: flow::named(el, "PreFlow")?,
        flows: flow::conditional(el)?,
        post_flow: flow::named(el, "PostFlow")?,
        fault_rules: fault::fault_rules(el)?,
        default_fault_rule: fault::default_fault_rule(el)?,
        connection: connection(el),
    })
}

fn connection(el: &Element) -> TargetConnection {
    if let Some(http) = el.child("HTTPTargetConnection") {
        TargetConnection::Http(http.clone())
    } else if let Some(local) = el.child("LocalTargetConnection") {
        TargetConnection::Local(local.clone())
    } else {
        TargetConnection::None
    }
}
