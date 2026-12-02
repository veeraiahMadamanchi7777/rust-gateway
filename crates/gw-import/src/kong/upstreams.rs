//! Kong upstreams and their targets: target servers behind a load
//! balancer. A service uses one when its host is the upstream's name.

use crate::fields::Fields;
use crate::model::{Algorithm, Server, Servers};
use crate::report::Entry;
use serde_json::Value;

/// An upstream, read, with what the report says about it.
pub struct Upstream {
    pub servers: Servers,
    pub notes: Vec<String>,
}

fn server(target: &Value, notes: &mut Vec<String>) -> Option<Server> {
    let mut fields = Fields::new(target);
    fields.covered(&["id", "tags", "upstream", "created_at"]);
    let text = fields.string("target")?;
    let weight = fields.int("weight").unwrap_or(100);
    notes.extend(fields.unread_notes());
    let (host, port) = match text.rsplit_once(':') {
        Some((host, port)) => (host.to_string(), port.parse().ok()?),
        None => (text.clone(), 8000),
    };
    let weight = u32::try_from(weight).ok().filter(|w| *w > 0)?;
    Some(Server { host, port, weight })
}

fn algorithm(name: &str, servers: &[Server], notes: &mut Vec<String>) -> Algorithm {
    let weighted = servers.windows(2).any(|w| w[0].weight != w[1].weight);
    match name {
        "least-connections" => Algorithm::LeastConnections,
        "round-robin" if weighted => Algorithm::Weighted,
        "round-robin" => Algorithm::RoundRobin,
        other => {
            notes.push(format!("the `{other}` algorithm became round robin"));
            Algorithm::RoundRobin
        }
    }
}

fn interval(checks: &Value, kind: &str) -> i64 {
    checks["active"][kind]["interval"].as_i64().unwrap_or(0)
}

/// Kong's checks are off when every interval and threshold is zero.
fn health_notes(checks: &Value, notes: &mut Vec<String>) {
    if interval(checks, "healthy") > 0 || interval(checks, "unhealthy") > 0 {
        notes.push("active health checks were not translated".into());
    }
    let passive = &checks["passive"]["unhealthy"];
    let counters = ["http_failures", "tcp_failures", "timeouts"];
    if counters
        .iter()
        .any(|c| passive[c].as_i64().unwrap_or(0) > 0)
    {
        notes.push("passive health checks were not translated".into());
    }
}

/// One upstream; `None`, with the reason, when it cannot be translated.
pub fn read(value: &Value) -> Result<(String, Upstream), Entry> {
    let mut fields = Fields::new(value);
    fields.covered(&["id", "tags", "created_at", "slots"]);
    fields.defaults(&[("hash_on", "none"), ("hash_fallback", "none")]);
    fields.defaults(&[("hash_on_cookie_path", "/"), ("use_srv_name", "false")]);
    let name = fields.string("name").unwrap_or_default();
    let label = format!("upstream `{name}`");
    let mut notes = Vec::new();
    let targets = fields.value("targets").unwrap_or_default();
    let targets = targets.as_array().cloned().unwrap_or_default();
    let servers: Vec<Server> = targets
        .iter()
        .filter_map(|t| server(t, &mut notes))
        .collect();
    if servers.is_empty() {
        return Err(Entry::not_translated(
            label,
            "it has no target with a weight above 0",
        ));
    }
    let named = fields.string("algorithm").unwrap_or("round-robin".into());
    let algorithm = algorithm(&named, &servers, &mut notes);
    health_notes(
        &fields.value("healthchecks").unwrap_or_default(),
        &mut notes,
    );
    notes.extend(fields.unread_notes());
    let servers = Servers {
        name: name.clone(),
        tls: false,
        path: "/".into(),
        algorithm,
        servers,
    };
    Ok((name, Upstream { servers, notes }))
}
