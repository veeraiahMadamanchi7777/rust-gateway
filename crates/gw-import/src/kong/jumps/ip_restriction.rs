//! Kong `ip-restriction` (priority 990) to AccessControl on the caller's
//! address: the `deny` ranges first, then the `allow` ranges; with an
//! allow list every other address is refused (kong/plugins/
//! ip-restriction/handler.lua). A refused call gets Kong's answer, set in
//! the fault rule: `status` (403) and `{"message": ...}`, by default
//! "IP address not allowed: <address>".

use super::literal::{self, VALUE};
use crate::prelude::*;

/// `10.0.0.0/8` or `192.168.1.10`: the address and the mask.
fn range(text: &str) -> Result<(String, String), Skip> {
    let (address, mask) = text.split_once('/').unwrap_or((text, ""));
    let ip: std::net::IpAddr = address
        .trim()
        .parse()
        .map_err(|_| Skip::because(format!("`{text}` is not an address or a CIDR range")))?;
    let full = if ip.is_ipv4() { "32" } else { "128" };
    let mask = if mask.is_empty() { full } else { mask };
    match mask.parse::<u8>() {
        Ok(_) => Ok((ip.to_string(), mask.to_string())),
        Err(_) => Err(Skip::because(format!("`{text}` has no valid mask"))),
    }
}

fn ranges(cfg: &mut Fields, name: &str) -> Result<Vec<(String, String)>, Skip> {
    let listed = cfg.strings(name).unwrap_or_default();
    listed.iter().map(|text| range(text)).collect()
}

fn rule(rules: &mut Node, action: &str, ranges: &[(String, String)]) {
    if ranges.is_empty() {
        return;
    }
    let rule = rules.child("MatchRule");
    rule.attr("action", action);
    for (address, mask) in ranges {
        rule.child("SourceAddress").attr("mask", mask).text(address);
    }
}

/// Kong's answer to a refused call, in the API's fault rule.
fn answer(cfg: &mut Fields, out: &mut Out, policy: &str) -> Result<(), Skip> {
    let status = cfg.int("status").unwrap_or(403);
    let message = cfg.string("message");
    let text = message.unwrap_or(format!("IP address not allowed: {VALUE}"));
    let json = serde_json::json!({ "message": text }).to_string();
    let mut written = Ok(());
    let condition = format!("acl.{policy}.failed = true");
    out.policy_if(Stage::Fault, "AssignMessage", condition, |p| {
        let set = p.child("Set");
        written = literal::payload_with(set, Some("application/json; charset=utf-8"), &json, "client.ip");
        set.child("StatusCode").text(status.to_string());
        p.child("IgnoreUnresolvedVariables").text("true");
        let to = p.child("AssignTo");
        to.attr("createNew", "false").attr("transport", "http");
        to.attr("type", "response");
    });
    written
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let allow = ranges(cfg, "allow")?;
    let deny = ranges(cfg, "deny")?;
    if allow.is_empty() && deny.is_empty() {
        return Err(Skip::because("neither allow nor deny lists an address"));
    }
    let otherwise = if allow.is_empty() { "ALLOW" } else { "DENY" };
    let policy = out.policy(Stage::Auth, "AccessControl", |p| {
        p.child("ClientIPVariable").text("client.ip");
        let rules = p.child("IPRules");
        rules.attr("noRuleMatchAction", otherwise);
        rule(rules, "DENY", &deny);
        rule(rules, "ALLOW", &allow);
    });
    let name = policy.name().to_string();
    answer(cfg, out, &name)
}
