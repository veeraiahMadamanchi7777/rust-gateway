//! Kong `cors` to the CORS policy. Kong runs it before authentication
//! (priority 2000), so it is in the Auth stage, ahead of `key-auth`.

use crate::prelude::*;

const KONG_METHODS: &str = "GET,HEAD,PUT,PATCH,POST,DELETE,OPTIONS,TRACE,CONNECT";

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.defaults(&[("private_network", "false")]);
    let origins = cfg.strings("origins").unwrap_or_default();
    if let Some(regex) = origins.iter().find(|o| o.contains(['\\', '^', '$', '(', '['])) {
        return Err(Skip::because(format!(
            "the origin `{regex}` is a regular expression; the CORS policy matches origins as written"
        )));
    }
    let any = origins.is_empty() || origins.iter().any(|o| o == "*");
    if any {
        out.approximated("Kong answers `*` for any origin; the CORS policy answers with the caller's origin");
    }
    let methods = cfg.strings("methods").map(|m| m.join(","));
    let headers = cfg.strings("headers").map(|h| h.join(","));
    let exposed = cfg.strings("exposed_headers").map(|h| h.join(","));
    let max_age = cfg.int("max_age");
    if max_age.is_none() {
        out.approximated("preflight answers carry `Access-Control-Max-Age: 1800`, which Kong leaves out");
    }
    let credentials = cfg.bool("credentials").unwrap_or(false);
    let answer_preflight = !cfg.bool("preflight_continue").unwrap_or(false);
    out.policy(Stage::Auth, "CORS", |p| {
        p.child("AllowOrigins").text(if any { "*".into() } else { origins.join(",") });
        p.child("AllowMethods").text(methods.unwrap_or(KONG_METHODS.into()));
        let echo = "{request.header.Access-Control-Request-Headers}".to_string();
        p.child("AllowHeaders").text(headers.unwrap_or(echo));
        if let Some(exposed) = exposed {
            p.child("ExposeHeaders").text(exposed);
        }
        p.child("MaxAge").text(max_age.unwrap_or(1800).to_string());
        p.child("AllowCredentials").text(credentials.to_string());
        p.child("GeneratePreflightResponse").text(answer_preflight.to_string());
    });
    Ok(())
}
