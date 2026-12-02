//! Kong `acl` (priority 950, after the authentication plugins): the
//! consumer's groups are looked up in the key value map the consumers'
//! `acls` became (`kong-acl-groups`, by app name); a call with no
//! consumer gets 401, one whose groups are not allowed (or are denied)
//! 403 "You cannot consume this service" (kong/plugins/acl/handler.lua),
//! and unless `hide_groups_header` the groups go upstream in
//! X-Consumer-Groups.

use super::literal;
use crate::kong::ACL_GROUPS;
use crate::prelude::*;

const GROUPS: &str = "kong.acl.groups";

/// A JavaRegex matching a list `a, b, c` that holds one of `groups`.
fn pattern(groups: &[String]) -> String {
    let special = |c: char| "\\.+*?()[]{}|^$".contains(c);
    let escape = |g: &String| {
        g.chars()
            .flat_map(|c| if special(c) { vec!['\\', c] } else { vec![c] })
            .collect::<String>()
    };
    let any: Vec<String> = groups.iter().map(escape).collect();
    format!("(.*, )?({})(, .*)?", any.join("|"))
}

/// Kong's `kong.response.error`: the status and `{"message": ...}`.
fn refuse(out: &mut Out, condition: String, status: u16, message: &str) -> Result<(), Skip> {
    let json = serde_json::json!({ "message": message }).to_string();
    let mut written = Ok(());
    out.policy_if(Stage::Auth, "RaiseFault", condition, |p| {
        let set = p.path("FaultResponse/Set");
        written = literal::payload(set, Some("application/json; charset=utf-8"), &json);
        set.child("StatusCode").text(status.to_string());
        p.child("IgnoreUnresolvedVariables").text("true");
    });
    written
}

/// The groups checked, and whether they are denied rather than allowed
/// (Kong reads `deny` when it lists a group, `allow` otherwise).
fn groups(cfg: &mut Fields) -> Result<(Vec<String>, bool), Skip> {
    if cfg.value("allow_when").is_some() || cfg.value("deny_when").is_some() {
        return Err(Skip::because("allow_when and deny_when, CEL expressions, are not translated"));
    }
    let allow = cfg.strings("allow").unwrap_or_default();
    let deny = cfg.strings("deny").unwrap_or_default();
    let (groups, denying) = match deny.is_empty() {
        true => (allow, false),
        false => (deny, true),
    };
    if groups.is_empty() {
        return Err(Skip::because("neither allow nor deny names a group"));
    }
    if groups.iter().any(|g| g.contains('"')) {
        return Err(Skip::because("a group name holds a double quote"));
    }
    Ok((groups, denying))
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.defaults(&[("always_use_authenticated_groups", "false")]);
    cfg.defaults(&[("include_consumer_groups", "false")]);
    let (groups, denying) = groups(cfg)?;
    out.config(Record::Kvm(ACL_GROUPS.into(), Vec::new()));
    refuse(out, "developer.app.name = null".into(), 401, "Unauthorized")?;
    out.policy_if(Stage::Auth, "KeyValueMapOperations", "developer.app.name != null", |p| {
        p.attr("mapIdentifier", ACL_GROUPS);
        p.child("Scope").text("environment");
        let get = p.child("Get").attr("assignTo", GROUPS);
        get.path("Key/Parameter").attr("ref", "developer.app.name");
    });
    let matched = format!("{GROUPS} ~~ \"{}\"", pattern(&groups));
    let blocked = if denying { matched } else { format!("NOT ({matched})") };
    refuse(out, blocked, 403, "You cannot consume this service")?;
    if !cfg.bool("hide_groups_header").unwrap_or(false) {
        out.policy_if(Stage::Auth, "AssignMessage", format!("{GROUPS} != null"), |p| {
            let header = p.path("Set/Headers/Header").attr("name", "X-Consumer-Groups");
            header.text(format!("{{{GROUPS}}}"));
            p.child("IgnoreUnresolvedVariables").text("true");
        });
    }
    Ok(())
}
