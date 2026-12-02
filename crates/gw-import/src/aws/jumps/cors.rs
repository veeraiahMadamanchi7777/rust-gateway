//! CORS (an HTTP API's configuration, or a REST API's OPTIONS mock that
//! sets the CORS headers) to the CORS policy. Preflights are answered
//! before any authorization, as AWS does.

use crate::prelude::*;

fn joined(cfg: &mut Fields, name: &str) -> Option<String> {
    cfg.strings(name).map(|list| list.join(","))
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let origins = cfg.strings("allowOrigins").unwrap_or_default();
    if origins.iter().any(|o| o == "*") {
        out.approximated("AWS answers `*` for any origin; the CORS policy answers with the caller's origin");
    }
    let methods = joined(cfg, "allowMethods");
    if methods.is_none() {
        out.approximated("no `allowMethods`: AWS sends no Access-Control-Allow-Methods; the CORS policy sends its default list");
    }
    let headers = joined(cfg, "allowHeaders");
    let exposed = joined(cfg, "exposeHeaders");
    let max_age = cfg.int("maxAge");
    if max_age.is_none() {
        out.approximated("preflight answers carry `Access-Control-Max-Age: 1800`, which AWS leaves out");
    }
    let credentials = cfg.bool("allowCredentials").unwrap_or(false);
    out.policy(Stage::Auth, "CORS", |p| {
        p.child("AllowOrigins").text(origins.join(","));
        if let Some(methods) = methods {
            p.child("AllowMethods").text(methods);
        }
        if let Some(headers) = headers {
            p.child("AllowHeaders").text(headers);
        }
        if let Some(exposed) = exposed {
            p.child("ExposeHeaders").text(exposed);
        }
        p.child("MaxAge").text(max_age.unwrap_or(1800).to_string());
        p.child("AllowCredentials").text(credentials.to_string());
        p.child("GeneratePreflightResponse").text("true");
    });
    Ok(())
}
