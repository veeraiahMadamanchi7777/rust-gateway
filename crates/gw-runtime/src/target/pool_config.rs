//! Reads `<LoadBalancer>` into a `Pool`.

use super::balancer;
use super::codes::CodeSet;
use super::pool::{Member, Pool};
use super::server::TargetServer;
use gw_core::Element;
use std::collections::BTreeMap;

fn number(element: &Element, child: &str, default: u32) -> Result<u32, String> {
    match element.child_text(child) {
        Some(text) => text
            .trim()
            .parse()
            .map_err(|_| format!("<{child}> must be a number")),
        None => Ok(default),
    }
}

fn flag(element: &Element, child: &str, default: bool) -> bool {
    let text = element.child_text(child);
    text.map_or(default, |t| t.trim().eq_ignore_ascii_case("true"))
}

fn member(element: &Element, servers: &BTreeMap<String, TargetServer>) -> Result<Member, String> {
    let name = element
        .attr("name")
        .ok_or("<Server> needs a `name` attribute")?;
    let server = servers.get(name);
    let server = server.ok_or_else(|| format!("target server `{name}` is not defined"))?;
    let mut server = server.clone();
    server.enabled = server.enabled && flag(element, "IsEnabled", true);
    let weight = number(element, "Weight", 1)?;
    Ok(Member::new(
        server,
        weight,
        flag(element, "IsFallback", false),
    ))
}

fn unhealthy(load_balancer: &Element) -> Result<CodeSet, String> {
    let Some(element) = load_balancer.child("ServerUnhealthyResponse") else {
        return Ok(CodeSet::default());
    };
    let codes: Vec<&str> = element
        .children_named("ResponseCode")
        .map(|c| c.text.as_str())
        .collect();
    CodeSet::parse(&codes.join(","))
}

pub fn parse(
    load_balancer: &Element,
    servers: &BTreeMap<String, TargetServer>,
    monitored: bool,
) -> Result<Pool, String> {
    let members: Result<Vec<_>, _> = load_balancer
        .children_named("Server")
        .map(|s| member(s, servers))
        .collect();
    let members = members?;
    if members.is_empty() {
        return Err("<LoadBalancer> needs at least one <Server>".to_string());
    }
    Ok(Pool {
        members,
        balancer: balancer::for_algorithm(load_balancer.child_text("Algorithm"))?,
        max_failures: number(load_balancer, "MaxFailures", 0)?,
        retry: flag(load_balancer, "RetryEnabled", true),
        unhealthy: unhealthy(load_balancer)?,
        monitored,
    })
}
