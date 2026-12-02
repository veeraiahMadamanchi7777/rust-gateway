//! An `http_proxy` integration: the request goes to the integration URI
//! as it came (the reader has made the URI the route's target), so only
//! a different backend verb is left to translate.

use crate::prelude::*;

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let ignored = ["passthroughBehavior", "responses", "payloadFormatVersion"];
    cfg.covered(&["cacheNamespace"]);
    cfg.covered(&ignored);
    cfg.defaults(&[("timeoutInMillis", "29000"), ("timeoutInMillis", "30000")]);
    cfg.defaults(&[("cacheKeyParameters", "[]")]);
    if let Some(verb) = cfg.string("httpMethod") {
        out.policy(Stage::Request, "AssignMessage", |p| {
            p.path("Set/Verb").text(verb);
            p.child("IgnoreUnresolvedVariables").text("false");
            p.child("AssignTo")
                .attr("createNew", "false")
                .attr("transport", "http")
                .attr("type", "request");
        });
    }
    Ok(())
}
