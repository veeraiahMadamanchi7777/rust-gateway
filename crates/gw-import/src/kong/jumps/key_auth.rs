//! Kong `key-auth` to VerifyAPIKey. Kong looks for the key in a header,
//! then in the query string; two VerifyAPIKey policies do the same, the
//! second only when the header is absent.

use crate::prelude::*;

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.defaults(&[("key_in_body", "false"), ("run_on_preflight", "true")]);
    if cfg.string("anonymous").is_some() {
        return Err(Skip::because("an anonymous consumer is not translated"));
    }
    let names = cfg.strings("key_names").unwrap_or(vec!["apikey".into()]);
    let name = names.first().ok_or(Skip::because("key_names is empty"))?;
    if names.len() > 1 {
        out.approximated("only the first of key_names is checked");
    }
    let in_header = cfg.bool("key_in_header").unwrap_or(true);
    let in_query = cfg.bool("key_in_query").unwrap_or(true);
    if !in_header && !in_query {
        return Err(Skip::because("key_in_header and key_in_query are both false"));
    }
    let header = format!("request.header.{name}");
    if in_header {
        let verify = out.policy(Stage::Auth, "VerifyAPIKey", |p| {
            p.child("APIKey").attr("ref", &header);
        });
        if in_query {
            verify.when(format!("{header} != null"));
        }
    }
    if in_query {
        let verify = out.policy(Stage::Auth, "VerifyAPIKey", |p| {
            p.child("APIKey").attr("ref", format!("request.queryparam.{name}"));
        });
        if in_header {
            verify.when(format!("{header} = null"));
        }
    }
    if cfg.bool("hide_credentials").unwrap_or(false) {
        out.policy(Stage::Auth, "AssignMessage", |p| {
            p.path("Remove/Headers/Header").attr("name", name);
            p.path("Remove/QueryParams/QueryParam").attr("name", name);
        });
    }
    Ok(())
}
