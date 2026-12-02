//! MuleSoft `header-injection` to AssignMessage: `inboundHeaders` are
//! added to the request before the backend call, `outboundHeaders` to
//! the response; an existing value is kept beside the new one, except
//! for the four headers MuleSoft overwrites. A value that is a DataWeave
//! expression reading one request value becomes a message template.

use super::super::expr;
use super::nested;
use crate::prelude::*;

/// The headers MuleSoft overwrites; any other is added beside an
/// existing value, never replacing it.
const OVERWRITTEN: &[&str] = &["access-control-allow-origin", "content-type", "content-length", "transfer-encoding"];

fn headers(cfg: &mut Fields, name: &str, out: &mut Out) -> Result<Vec<(String, String)>, Skip> {
    let mut found = Vec::new();
    for mut entry in nested::objects(cfg, name)? {
        let key = entry.string("key").ok_or(Skip::because(format!("an entry of `{name}` has no key")))?;
        if key.contains("#[") {
            return Err(Skip::because(format!("the header name `{key}` is a DataWeave expression")));
        }
        let value = entry.string("value").unwrap_or_default();
        found.push((key, expr::template(&value).map_err(Skip)?));
        nested::done(out, name, &entry)?;
    }
    Ok(found)
}

fn assign(out: &mut Out, stage: Stage, headers: Vec<(String, String)>) {
    if headers.is_empty() {
        return;
    }
    out.policy(stage, "AssignMessage", |p| {
        for (name, value) in headers {
            let action = match OVERWRITTEN.contains(&name.to_lowercase().as_str()) {
                true => "Set/Headers/Header",
                false => "Add/Headers/Header",
            };
            p.path(action).attr("name", name).text(value);
        }
        p.child("IgnoreUnresolvedVariables").text("true");
    });
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let inbound = headers(cfg, "inboundHeaders", out)?;
    let outbound = headers(cfg, "outboundHeaders", out)?;
    if inbound.is_empty() && outbound.is_empty() {
        return Err(Skip::because("it injects no header"));
    }
    assign(out, Stage::Request, inbound);
    assign(out, Stage::Response, outbound);
    Ok(())
}
