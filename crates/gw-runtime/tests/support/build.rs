//! Small builders for `ApiProxy` values, standing in for the bundle loader.

use gw_bundle::*;
use gw_core::{Element, PolicyDef};
use gw_expr::Condition;

pub fn node(name: &str, text: &str) -> Element {
    Element {
        name: name.to_string(),
        text: text.to_string(),
        ..Default::default()
    }
}

pub fn parent(name: &str, children: Vec<Element>) -> Element {
    Element {
        name: name.to_string(),
        children,
        ..Default::default()
    }
}

pub fn with_attr(mut element: Element, name: &str, value: &str) -> Element {
    element.attrs.push((name.to_string(), value.to_string()));
    element
}

pub fn policy(kind: &str, name: &str, children: Vec<Element>) -> PolicyDef {
    let config = with_attr(parent(kind, children), "name", name);
    PolicyDef::from_element(config).expect("policy definition")
}

/// Appends its own name to the `x-marks` header.
pub fn mark(name: &str) -> PolicyDef {
    policy("Mark", name, vec![])
}

pub fn fail(name: &str, fault: &str, status: u16) -> PolicyDef {
    let children = vec![node("Name", fault), node("Status", &status.to_string())];
    policy("Fail", name, children)
}

/// Copies flow variables to `x-var-<name>` response headers.
pub fn show(name: &str, vars: &[&str]) -> PolicyDef {
    policy("Show", name, vars.iter().map(|v| node("Var", v)).collect())
}

pub fn record(name: &str, key: &str) -> PolicyDef {
    policy("Record", name, vec![node("Key", key)])
}

pub fn call_flow(name: &str, shared_flow: &str) -> PolicyDef {
    policy("Call", name, vec![node("SharedFlow", shared_flow)])
}

pub fn set_var(name: &str, var: &str, value: &str) -> PolicyDef {
    policy("Set", name, vec![node("Var", var), node("Value", value)])
}

pub fn cond(source: &str) -> Option<Condition> {
    Some(Condition::parse(source).expect("condition"))
}

pub fn step(name: &str) -> Step {
    Step {
        name: name.to_string(),
        condition: None,
    }
}

pub fn step_if(name: &str, condition: &str) -> Step {
    Step {
        name: name.to_string(),
        condition: cond(condition),
    }
}

pub fn steps(names: &[&str]) -> Vec<Step> {
    names.iter().map(|n| step(n)).collect()
}

pub fn flow(name: &str, condition: Option<&str>, request: &[&str], response: &[&str]) -> Flow {
    Flow {
        name: name.to_string(),
        condition: condition.and_then(cond),
        request: steps(request),
        response: steps(response),
    }
}

pub fn fault_rule(name: &str, condition: Option<&str>, step_names: &[&str]) -> FaultRule {
    FaultRule {
        name: name.to_string(),
        condition: condition.and_then(cond),
        steps: steps(step_names),
    }
}

pub fn default_rule(step_names: &[&str], always_enforce: bool) -> DefaultFaultRule {
    DefaultFaultRule {
        name: "default-rule".to_string(),
        steps: steps(step_names),
        always_enforce,
    }
}

pub fn connection(children: Vec<Element>) -> TargetConnection {
    TargetConnection::Http(parent("HTTPTargetConnection", children))
}

pub fn target(name: &str, url: &str) -> TargetEndpoint {
    TargetEndpoint {
        name: name.to_string(),
        connection: connection(vec![node("URL", url)]),
        ..Default::default()
    }
}

pub fn route(name: &str, condition: Option<&str>, target: RouteTarget) -> RouteRule {
    RouteRule {
        name: name.to_string(),
        condition: condition.and_then(cond),
        target,
    }
}

pub fn to_endpoint(name: &str) -> RouteTarget {
    RouteTarget::Endpoint(name.to_string())
}

pub struct ProxyBuilder(pub ApiProxy);

/// A proxy with one proxy endpoint named `default` and no route rules.
pub fn proxy(name: &str, base_path: &str) -> ProxyBuilder {
    let endpoint = ProxyEndpoint {
        name: "default".to_string(),
        base_path: base_path.to_string(),
        ..Default::default()
    };
    ProxyBuilder(ApiProxy {
        name: name.to_string(),
        revision: "1".to_string(),
        proxy_endpoints: vec![endpoint],
        ..Default::default()
    })
}

impl ProxyBuilder {
    pub fn policy(mut self, def: PolicyDef) -> Self {
        self.0.policies.insert(def.name.clone(), def);
        self
    }

    pub fn marks(self, names: &[&str]) -> Self {
        names.iter().fold(self, |b, n| b.policy(mark(n)))
    }

    pub fn endpoint(mut self, edit: impl FnOnce(&mut ProxyEndpoint)) -> Self {
        edit(&mut self.0.proxy_endpoints[0]);
        self
    }

    /// Add a target endpoint and a route rule of the same name to it.
    pub fn target(mut self, target: TargetEndpoint) -> Self {
        let name = target.name.clone();
        self.0.target_endpoints.push(target);
        self.route(route(&name, None, to_endpoint(&name)))
    }

    pub fn route(mut self, rule: RouteRule) -> Self {
        self.0.proxy_endpoints[0].route_rules.push(rule);
        self
    }

    pub fn build(self) -> ApiProxy {
        self.0
    }
}

pub fn shared_flow(name: &str, policies: Vec<PolicyDef>) -> SharedFlowBundle {
    let flow = SharedFlow {
        name: "default".to_string(),
        steps: policies.iter().map(|p| step(&p.name)).collect(),
    };
    SharedFlowBundle {
        name: name.to_string(),
        revision: "1".to_string(),
        flows: vec![flow],
        policies: policies.into_iter().map(|p| (p.name.clone(), p)).collect(),
        ..Default::default()
    }
}
