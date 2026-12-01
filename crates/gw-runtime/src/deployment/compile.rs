//! Turns one `ApiProxy` into its compiled form.

use super::compiled::*;
use super::policies::PolicySet;
use super::proxy_properties::ProxyProperties;
use crate::error::DeployError;
use crate::router::BasePath;
use crate::target::{Connection, HttpTarget, TargetContext};
use gw_bundle::*;

fn flow_set(
    set: &PolicySet,
    pre: &Flow,
    flows: &[Flow],
    post: &Flow,
) -> Result<FlowSet, DeployError> {
    let conditional: Result<Vec<_>, _> = flows.iter().map(|f| set.flow(f, "")).collect();
    Ok(FlowSet {
        pre: set.flow(pre, "PreFlow")?,
        conditional: conditional?,
        post: set.flow(post, "PostFlow")?,
    })
}

fn faults(
    set: &PolicySet,
    rules: &[FaultRule],
    default: &Option<DefaultFaultRule>,
) -> Result<FaultHandling, DeployError> {
    let mut compiled = Vec::new();
    for rule in rules {
        compiled.push(CompiledFaultRule {
            name: rule.name.clone(),
            condition: rule.condition.clone(),
            steps: set.steps(&rule.steps)?,
        });
    }
    let default = match default {
        Some(rule) => Some(CompiledDefaultRule {
            name: rule.name.clone(),
            steps: set.steps(&rule.steps)?,
            always_enforce: rule.always_enforce,
        }),
        None => None,
    };
    Ok(FaultHandling {
        rules: compiled,
        default,
    })
}

fn route(proxy: &ApiProxy, rule: &RouteRule) -> Result<CompiledRoute, DeployError> {
    let destination = match &rule.target {
        RouteTarget::Null => Destination::Null,
        RouteTarget::Url(url) => {
            let direct = HttpTarget::direct(url).map_err(|message| DeployError::Target {
                proxy: proxy.name.clone(),
                target: url.clone(),
                message,
            })?;
            Destination::Url(Box::new(direct))
        }
        RouteTarget::Endpoint(name) => {
            let found = proxy.target_endpoints.iter().position(|t| &t.name == name);
            Destination::Endpoint(found.ok_or_else(|| DeployError::UnknownTarget {
                proxy: proxy.name.clone(),
                rule: rule.name.clone(),
                target: name.clone(),
            })?)
        }
    };
    Ok(CompiledRoute {
        name: rule.name.clone(),
        condition: rule.condition.clone(),
        destination,
    })
}

fn proxy_endpoint(
    proxy: &ApiProxy,
    set: &PolicySet,
    endpoint: &ProxyEndpoint,
) -> Result<CompiledProxyEndpoint, DeployError> {
    let routes: Result<Vec<_>, _> = endpoint
        .route_rules
        .iter()
        .map(|r| route(proxy, r))
        .collect();
    let properties = ProxyProperties::parse(&endpoint.properties);
    let properties = properties.map_err(|message| DeployError::Endpoint {
        proxy: proxy.name.clone(),
        endpoint: endpoint.name.clone(),
        message,
    })?;
    Ok(CompiledProxyEndpoint {
        name: endpoint.name.clone(),
        base_path: endpoint.base_path.clone(),
        pattern: BasePath::parse(&endpoint.base_path),
        flows: flow_set(
            set,
            &endpoint.pre_flow,
            &endpoint.flows,
            &endpoint.post_flow,
        )?,
        post_client: set.steps(&endpoint.post_client_flow.response)?,
        faults: faults(set, &endpoint.fault_rules, &endpoint.default_fault_rule)?,
        routes: routes?,
        properties,
    })
}

fn target_endpoint(
    proxy: &ApiProxy,
    set: &PolicySet,
    endpoint: &TargetEndpoint,
    targets: &TargetContext,
) -> Result<CompiledTargetEndpoint, DeployError> {
    let connection = Connection::build(&endpoint.connection, targets);
    let connection = connection.map_err(|message| DeployError::Target {
        proxy: proxy.name.clone(),
        target: endpoint.name.clone(),
        message,
    })?;
    Ok(CompiledTargetEndpoint {
        name: endpoint.name.clone(),
        flows: flow_set(
            set,
            &endpoint.pre_flow,
            &endpoint.flows,
            &endpoint.post_flow,
        )?,
        faults: faults(set, &endpoint.fault_rules, &endpoint.default_fault_rule)?,
        connection,
    })
}

pub fn proxy(
    proxy: &ApiProxy,
    set: &PolicySet,
    targets: &TargetContext,
) -> Result<CompiledProxy, DeployError> {
    let mut proxy_endpoints = Vec::new();
    for endpoint in &proxy.proxy_endpoints {
        proxy_endpoints.push(proxy_endpoint(proxy, set, endpoint)?);
    }
    let mut target_endpoints = Vec::new();
    for endpoint in &proxy.target_endpoints {
        target_endpoints.push(target_endpoint(proxy, set, endpoint, targets)?);
    }
    Ok(CompiledProxy {
        name: proxy.name.clone(),
        revision: proxy.revision.clone(),
        proxy_endpoints,
        target_endpoints,
    })
}
