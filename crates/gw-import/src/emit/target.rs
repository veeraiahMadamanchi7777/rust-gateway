//! Target endpoints (a URL, or target servers behind a load balancer)
//! and the target server records they name.

use super::flow::pre_and_post;
use super::route_extra::{own_target_policies, own_target_steps, own_url};
use super::routes::Endpoint;
use crate::model::{Algorithm, Api, Route, Servers, Upstream};
use crate::node::{leaf, Node};
use serde_json::{json, Value};

/// One target endpoint: its name, the first route that uses it, and
/// the path it keeps after the upstream's (or the route's URL's) own.
type Wanted<'a> = (String, &'a Route, String);

/// The target endpoints the routes of `endpoints` use.
fn wanted<'a>(endpoints: &[Endpoint<'a>]) -> Vec<Wanted<'a>> {
    let mut found: Vec<Wanted> = Vec::new();
    for endpoint in endpoints {
        for reached in &endpoint.routes {
            let Some(name) = endpoint.target_of(reached) else {
                continue;
            };
            if !found.iter().any(|(n, _, _)| *n == name) {
                found.push((name, reached.route, endpoint.kept(reached)));
            }
        }
    }
    found.sort_by_key(|(name, _, _)| name != "default");
    found
}

/// The policies the target endpoints of a route with a URL of its own
/// run before the call (a URL built at call time).
pub fn own_policies(endpoints: &[Endpoint]) -> Vec<Node> {
    let each = wanted(endpoints).into_iter();
    each.flat_map(|(name, route, _)| own_target_policies(&name, route))
        .collect()
}

fn joined(base: &str, extra: &str) -> String {
    match extra {
        "" | "/" => base.to_string(),
        _ => format!("{}{extra}", base.trim_end_matches('/')),
    }
}

/// The server's name in the target server records.
pub fn server_name(servers: &Servers, index: usize) -> String {
    format!("{}-{}", servers.name, index + 1)
}

fn load_balancer(servers: &Servers) -> Node {
    let mut balancer = Node::new("LoadBalancer");
    let algorithm = match servers.algorithm {
        Algorithm::RoundRobin => "RoundRobin",
        Algorithm::Weighted => "Weighted",
        Algorithm::LeastConnections => "LeastConnections",
    };
    balancer.push(leaf("Algorithm", algorithm));
    for (index, server) in servers.servers.iter().enumerate() {
        let node = balancer.child("Server");
        node.attr("name", server_name(servers, index));
        if servers.algorithm == Algorithm::Weighted {
            node.push(leaf("Weight", server.weight.to_string()));
        }
    }
    balancer
}

fn connection(api: &Api, own: Option<&str>, extra: &str) -> Node {
    let mut connection = Node::new("HTTPTargetConnection");
    match (own, &api.upstream) {
        (Some(url), _) => {
            connection.push(leaf("URL", joined(url, extra)));
        }
        (None, Upstream::Url(url)) => {
            connection.push(leaf("URL", joined(url, extra)));
        }
        (None, Upstream::Servers(servers)) => {
            connection.push(load_balancer(servers));
            connection.push(leaf("Path", joined(&servers.path, extra)));
        }
    }
    if !api.properties.is_empty() {
        let properties = connection.child("Properties");
        for (name, value) in &api.properties {
            properties.child("Property").attr("name", name).text(value);
        }
    }
    connection
}

/// Every `<TargetEndpoint>` the API's routes use.
pub fn target_endpoints(api: &Api, endpoints: &[Endpoint]) -> Vec<Node> {
    let make = |(name, route, extra): Wanted| {
        let mut node = Node::new("TargetEndpoint");
        node.attr("name", &name);
        let (pre, post) = pre_and_post(&own_target_steps(&name, route), &[]);
        node.push(pre);
        node.push(Node::new("Flows"));
        node.push(post);
        node.push(connection(api, own_url(route).as_deref(), &extra));
        node
    };
    wanted(endpoints).into_iter().map(make).collect()
}

/// The target server records of an API's upstream.
pub fn target_servers(api: &Api) -> Vec<Value> {
    let Upstream::Servers(servers) = &api.upstream else {
        return Vec::new();
    };
    let record = |(index, server): (usize, &crate::model::Server)| {
        let mut record = json!({
            "name": server_name(servers, index),
            "host": server.host,
            "port": server.port,
            "isEnabled": true,
        });
        if servers.tls {
            record["sSLInfo"] = json!({"enabled": true});
        }
        record
    };
    servers.servers.iter().enumerate().map(record).collect()
}
