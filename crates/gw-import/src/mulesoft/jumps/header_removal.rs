//! MuleSoft `header-removal` to AssignMessage: `inboundHeaders` are
//! removed from the request before the backend call, `outboundHeaders`
//! from the response.

use crate::prelude::*;

fn names(cfg: &mut Fields, name: &str) -> Result<Vec<String>, Skip> {
    let names = cfg.strings(name).unwrap_or_default();
    match names.iter().find(|n| n.contains(['*', '#', '['])) {
        Some(odd) => Err(Skip::because(format!("the header `{odd}` is a pattern or an expression"))),
        None => Ok(names),
    }
}

fn remove(out: &mut Out, stage: Stage, names: Vec<String>) {
    if names.is_empty() {
        return;
    }
    out.policy(stage, "AssignMessage", |p| {
        for name in names {
            p.path("Remove/Headers/Header").attr("name", name);
        }
    });
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let inbound = names(cfg, "inboundHeaders")?;
    let outbound = names(cfg, "outboundHeaders")?;
    if inbound.is_empty() && outbound.is_empty() {
        return Err(Skip::because("it removes no header"));
    }
    remove(out, Stage::Request, inbound);
    remove(out, Stage::Response, outbound);
    Ok(())
}
