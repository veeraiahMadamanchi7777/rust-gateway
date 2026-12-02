//! Target endpoints (a URL, or target servers behind a load balancer)
//! and the target server records they name.

use super::flow::pre_and_post;
use super::routes::Endpoint;
use crate::model::{Algorithm, Api, Servers, Upstream};
use crate::node::{leaf, Node};
use serde_json::{json, Value};

/// The target endpoints the routes of `endpoints` use, by name, each
/// with the path it adds after the upstream's own (`""` or a base path).
fn wanted(endpoints: &[Endpoint]) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for endpoint in endpoints {
        for route in &endpoint.routes {
            let name = endpoint.target_of(route);
            let extra = match route.strip_path {
                true => String::new(),
                false => endpoint.base_path.clone(),
            };
            if !found.iter().any(|(n, _)| *n == name) {
                found.push((name, extra));
            }
        }
    }
    found.sort_by_key(|(name, _)| name != "default");
    found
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

fn connection(api: &Api, extra: &str) -> Node {
    let mut connection = Node::new("HTTPTargetConnection");
    match &api.upstream {
        Upstream::Url(url) => {
            connection.push(leaf("URL", joined(url, extra)));
        }
        Upstream::Servers(servers) => {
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
    let make = |(name, extra): (String, String)| {
        let mut node = Node::new("TargetEndpoint");
        node.attr("name", name);
        let (pre, post) = pre_and_post(&[], &[]);
        node.push(pre);
        node.push(Node::new("Flows"));
        node.push(post);
        node.push(connection(api, &extra));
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
