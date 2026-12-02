//! Global policies: one shared flow per flow hook point, `global-request`
//! on the pre-proxy hook and `global-response` on the post-proxy hook, so
//! they run for every proxy of the environment.

use super::bundle::shared_flow_bundle;
use super::config::Config;
use super::flow::step;
use super::Files;
use crate::node::Node;
use crate::place::{Placement, Step};

fn shared_flow(steps: &[Step]) -> Node {
    let mut flow = Node::new("SharedFlow");
    flow.attr("name", "default");
    for each in steps {
        flow.push(step(each));
    }
    flow
}

fn one(name: &str, steps: &[Step], placement: &Placement, files: &mut Files) {
    let used = |p: &&Node| {
        let name = p.attribute("name").unwrap_or_default();
        steps.iter().any(|s| s.name == name)
    };
    let shared = placement.shared_policies();
    let policies: Vec<Node> = shared.into_iter().filter(used).cloned().collect();
    shared_flow_bundle(name, shared_flow(steps), policies, files);
}

/// The shared flow bundles and their flow hooks; returns the bundle
/// directories written.
pub fn emit(placement: &Placement, config: &mut Config, files: &mut Files) -> Vec<String> {
    let hooks = [
        (
            "global-request",
            "PreProxyFlowHook",
            &placement.hooks.request,
        ),
        (
            "global-response",
            "PostProxyFlowHook",
            &placement.hooks.response,
        ),
    ];
    let mut written = Vec::new();
    for (name, point, steps) in hooks {
        if steps.is_empty() {
            continue;
        }
        one(name, steps, placement, files);
        config.hook(point, name);
        written.push(name.to_string());
    }
    written
}
