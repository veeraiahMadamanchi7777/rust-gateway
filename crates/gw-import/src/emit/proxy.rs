//! Proxy endpoints: the base path, the API's PreFlow and PostFlow, one
//! conditional flow per route and the route rules to the targets.

use super::flow::{pre_and_post, side};
use super::routes::{condition, Endpoint};
use crate::node::{leaf, Node};
use crate::place::{ApiSteps, Sides, Step};

/// The policy that answers a call no route takes, as the source would.
pub fn no_route_policy(name: &str) -> Node {
    let mut policy = Node::new("RaiseFault");
    policy
        .attr("continueOnError", "false")
        .attr("enabled", "true")
        .attr("name", name);
    policy.push(leaf("DisplayName", name));
    let set = policy.path("FaultResponse/Set");
    set.child("Payload")
        .attr("contentType", "application/json")
        .attr("variablePrefix", "@")
        .attr("variableSuffix", "#")
        .text(r#"{"message":"no Route matched with those values"}"#);
    set.push(leaf("StatusCode", "404"));
    set.push(leaf("ReasonPhrase", "Not Found"));
    policy.push(leaf("IgnoreUnresolvedVariables", "true"));
    policy
}

fn route_flow(name: &str, sides: &Sides, condition: Option<String>) -> Node {
    let mut node = Node::new("Flow");
    node.attr("name", name);
    node.push(side("Request", &sides.request));
    node.push(side("Response", &sides.response));
    if let Some(condition) = condition {
        node.push(leaf("Condition", condition));
    }
    node
}

fn flows(endpoint: &Endpoint, steps: &ApiSteps, no_route: &str) -> Node {
    let mut flows = Node::new("Flows");
    for reached in &endpoint.routes {
        let route = reached.route;
        let sides = steps.routes.get(&route.name).cloned().unwrap_or_default();
        flows.push(route_flow(&route.name, &sides, condition(route)));
    }
    if !endpoint.has_catch_all() {
        let raise = Step {
            name: no_route.to_string(),
            condition: None,
        };
        let sides = Sides {
            request: vec![raise],
            response: Vec::new(),
        };
        flows.push(route_flow("no-route", &sides, None));
    }
    flows
}

fn route_rules(endpoint: &Endpoint, into: &mut Node) {
    for reached in &endpoint.routes {
        let rule = into.child("RouteRule");
        rule.attr("name", &reached.route.name);
        let condition = condition(reached.route);
        if let Some(condition) = &condition {
            rule.push(leaf("Condition", condition));
        }
        if let Some(target) = endpoint.target_of(reached) {
            rule.push(leaf("TargetEndpoint", target));
        }
        if condition.is_none() {
            return;
        }
    }
}

/// One `<ProxyEndpoint>`.
pub fn proxy_endpoint(endpoint: &Endpoint, steps: &ApiSteps, no_route: &str) -> Node {
    let mut node = Node::new("ProxyEndpoint");
    node.attr("name", &endpoint.name);
    let (pre, post) = pre_and_post(&steps.flow.request, &steps.flow.response);
    node.push(pre);
    node.push(flows(endpoint, steps, no_route));
    node.push(post);
    if !steps.fault.is_empty() {
        let rule = node.child("DefaultFaultRule");
        rule.attr("name", "default");
        steps
            .fault
            .iter()
            .for_each(|s| _ = rule.push(super::flow::step(s)));
        rule.push(leaf("AlwaysEnforce", "false"));
    }
    let connection = node.child("HTTPProxyConnection");
    connection.push(leaf("BasePath", &endpoint.base_path));
    route_rules(endpoint, &mut node);
    node
}
