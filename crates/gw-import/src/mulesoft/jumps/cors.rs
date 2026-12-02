//! MuleSoft `cors` to the CORS policy. A public resource mirrors the
//! preflight (the caller's origin, method and headers), as documented,
//! so it allows every origin; otherwise the origin groups list the origins with their
//! methods, headers and max age. MuleSoft answers preflights itself, so
//! the policy does too, before authentication (the Auth stage).

use super::nested;
use crate::prelude::*;

/// MuleSoft's documented default of `allowedMethods`.
const EVERY_METHOD: &str = "CONNECT,DELETE,GET,OPTIONS,PATCH,POST,PUT,TRACE";

/// MuleSoft's documented default of `accessControlMaxAge`, in seconds.
const MAX_AGE: i64 = 30;

#[derive(PartialEq)]
struct Group {
    methods: Option<String>,
    headers: Option<String>,
    exposed: Option<String>,
    max_age: Option<i64>,
}

/// The allowed `methodName`s of `allowedMethods`.
fn methods(group: &mut Fields, out: &mut Out) -> Result<Option<String>, Skip> {
    let mut allowed = Vec::new();
    let entries = nested::objects(group, "allowedMethods")?;
    if entries.is_empty() {
        return Ok(None);
    }
    for mut entry in entries {
        let name = entry.string("methodName").unwrap_or_default();
        if entry.bool("isAllowed").unwrap_or(true) {
            allowed.push(name.to_uppercase());
        }
        nested::done(out, "allowedMethods", &entry)?;
    }
    Ok(Some(allowed.join(",")))
}

fn group(mut fields: Fields, origins: &mut Vec<String>, out: &mut Out) -> Result<Group, Skip> {
    fields.covered(&["originGroupName"]);
    origins.extend(fields.strings("origins").unwrap_or_default());
    let group = Group {
        methods: methods(&mut fields, out)?,
        headers: fields.strings("headers").map(|h| h.join(",")),
        exposed: fields.strings("exposedHeaders").map(|h| h.join(",")),
        max_age: fields.int("accessControlMaxAge"),
    };
    nested::done(out, "originGroups", &fields)?;
    Ok(group)
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.defaults(&[("originGroups", "[]")]);
    let public = cfg.bool("publicResource").unwrap_or(true);
    let credentials = cfg.bool("supportCredentials").unwrap_or(false);
    let mut origins = Vec::new();
    let mut groups = Vec::new();
    for fields in nested::objects(cfg, "originGroups")? {
        groups.push(group(fields, &mut origins, out)?);
    }
    if !public && origins.is_empty() {
        return Err(Skip::because("no origin group lists an origin"));
    }
    if groups.iter().any(|g| Some(g) != groups.first()) {
        out.approximated("the methods, headers and max age of the first origin group apply to all");
    }
    let first = groups.into_iter().next();
    let first = first.unwrap_or(Group { methods: None, headers: None, exposed: None, max_age: None });
    out.policy(Stage::Auth, "CORS", |p| {
        p.child("AllowOrigins").text(if public { "*".into() } else { origins.join(",") });
        let mirrored = "{request.header.Access-Control-Request-Method}".to_string();
        let every = if public { mirrored } else { EVERY_METHOD.into() };
        p.child("AllowMethods").text(first.methods.unwrap_or(every));
        let echo = "{request.header.Access-Control-Request-Headers}".to_string();
        p.child("AllowHeaders").text(first.headers.unwrap_or(echo));
        if let Some(exposed) = first.exposed {
            p.child("ExposeHeaders").text(exposed);
        }
        p.child("MaxAge").text(first.max_age.unwrap_or(MAX_AGE).to_string());
        p.child("AllowCredentials").text(credentials.to_string());
        p.child("GeneratePreflightResponse").text("true");
    });
    Ok(())
}
