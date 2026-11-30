use super::steps::{condition, scoped, steps};
use super::Res;
use crate::model::Flow;
use gw_core::Element;

/// A `<PreFlow>`, `<PostFlow>`, `<PostClientFlow>` or `<Flow>` element.
pub fn flow(el: &Element) -> Res<Flow> {
    Ok(Flow {
        name: el.attr("name").unwrap_or_default().to_string(),
        condition: condition(el)?,
        request: direction(el, "Request")?,
        response: direction(el, "Response")?,
    })
}

/// A fixed flow such as `<PreFlow>`; empty when the endpoint has none.
pub fn named(endpoint: &Element, name: &str) -> Res<Flow> {
    match endpoint.child(name) {
        Some(el) => flow(el),
        None => Ok(Flow::default()),
    }
}

/// The conditional flows under `<Flows>`, in document order.
pub fn conditional(endpoint: &Element) -> Res<Vec<Flow>> {
    let Some(flows) = endpoint.child("Flows") else {
        return Ok(Vec::new());
    };
    flows
        .children_named("Flow")
        .map(|el| scoped(flows, flow(el)))
        .collect()
}

fn direction(flow: &Element, name: &str) -> Res<Vec<crate::model::Step>> {
    match flow.child(name) {
        Some(el) => scoped(flow, steps(el)),
        None => Ok(Vec::new()),
    }
}
