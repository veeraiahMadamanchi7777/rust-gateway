//! Kong `correlation-id` (priority 100001, before every other request
//! plugin): a call without `header_name`, or with it empty, gets the
//! gateway's message id, a UUID; with `echo_downstream` the value goes
//! back on the response and on the gateway's own answers (faults), as
//! Kong's header filter sends it on every answer.

use crate::prelude::*;

fn echo(out: &mut Out, stage: Stage, header: &str) {
    let condition = format!("request.header.{header} != null");
    out.policy_if(stage, "AssignMessage", condition, |p| {
        let set = p.path("Set/Headers/Header").attr("name", header);
        set.text(format!("{{request.header.{header}}}"));
        p.child("IgnoreUnresolvedVariables").text("true");
        let to = p.child("AssignTo");
        to.attr("createNew", "false").attr("transport", "http");
        to.attr("type", "response");
    });
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let header = cfg.string("header_name").unwrap_or("Kong-Request-ID".into());
    let generator = cfg.string("generator").unwrap_or("uuid#counter".into());
    match generator.as_str() {
        "uuid" => {}
        "uuid#counter" | "tracker" => out.approximated(format!(
            "the id is a UUID per call (the gateway's message id), where Kong's generator \
             `{generator}` makes another form of unique id"
        )),
        other => return Err(Skip::because(format!("the generator `{other}` is not known"))),
    }
    let missing = format!("request.header.{header} = null OR request.header.{header} = \"\"");
    out.policy_if(Stage::Auth, "AssignMessage", missing, |p| {
        let set = p.path("Set/Headers/Header").attr("name", &header);
        set.text("{messageid}");
        p.child("IgnoreUnresolvedVariables").text("true");
    });
    if cfg.bool("echo_downstream").unwrap_or(false) {
        echo(out, Stage::Response, &header);
        echo(out, Stage::Fault, &header);
    }
    Ok(())
}
