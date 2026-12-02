//! What `ip-allowlist` and `ip-blocklist` share: the addresses and CIDR
//! ranges of `ips` (whole octets such as `192.168` are a range too),
//! checked against the address `ipExpression` reads (by default the
//! first of `X-Forwarded-For`, as MuleSoft documents), with an
//! AccessControl policy.

use super::super::expr;
use crate::prelude::*;

/// MuleSoft's documented default of `ipExpression`.
const FORWARDED: &str = "#[attributes.headers['x-forwarded-for']]";

/// `192.168` (MuleSoft's range by leading octets) as `192.168.0.0/16`.
fn octets(text: &str) -> Option<String> {
    let parts: Vec<&str> = text.split('.').collect();
    let number = |p: &&str| !p.is_empty() && p.len() <= 3 && p.chars().all(|c| c.is_ascii_digit());
    if parts.len() >= 4 || !parts.iter().all(number) {
        return None;
    }
    let mut full = parts.clone();
    full.resize(4, "0");
    Some(format!("{}/{}", full.join("."), parts.len() * 8))
}

/// `10.0.0.0/8`, `192.168.1.10` or `192.168`: the address and the mask.
fn range(text: &str) -> Result<(String, String), Skip> {
    let text = &octets(text.trim()).unwrap_or(text.to_string());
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

/// The variable `<ClientIPVariable>` names; `None` for the first address
/// of `X-Forwarded-For`, which AccessControl reads itself.
fn source(expression: &str, out: &mut Out) -> Result<Option<String>, Skip> {
    let variable = expr::variable(expression).ok_or(Skip::because(format!(
        "the ipExpression `{expression}` is not translated; set a ClientIPVariable by hand"
    )))?;
    if variable == "request.header.x-forwarded-for" {
        out.approximated("without an X-Forwarded-For header, the caller's own address is checked");
        return Ok(None);
    }
    Ok(Some(variable))
}

/// The AccessControl policy: the listed ranges get `listed` (`ALLOW` or
/// `DENY`), every other address the opposite.
pub fn access_control(cfg: &mut Fields, out: &mut Out, allow: bool) -> Result<(), Skip> {
    let ips = cfg.strings("ips").unwrap_or_default();
    if ips.is_empty() {
        return Err(Skip::because("`ips` lists no address"));
    }
    let ranges = ips
        .iter()
        .map(|ip| range(ip))
        .collect::<Result<Vec<_>, _>>()?;
    let expression = cfg.string("ipExpression").unwrap_or(FORWARDED.into());
    let variable = source(&expression, out)?;
    let (listed, other) = if allow {
        ("ALLOW", "DENY")
    } else {
        ("DENY", "ALLOW")
    };
    out.policy(Stage::Auth, "AccessControl", |p| {
        match &variable {
            Some(variable) => p.child("ClientIPVariable").text(variable),
            None => p.child("ValidateBasedOn").text("X_FORWARDED_FOR_FIRST_IP"),
        };
        let rules = p.child("IPRules").attr("noRuleMatchAction", other);
        let rule = rules.child("MatchRule").attr("action", listed);
        for (address, mask) in ranges {
            rule.child("SourceAddress").attr("mask", mask).text(address);
        }
    });
    Ok(())
}
