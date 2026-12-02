//! MuleSoft `cors` to the CORS policy. A public resource allows every
//! origin; otherwise the origin groups list the origins with their
//! methods, headers and max age. MuleSoft answers preflights itself, so
//! the policy does too, before authentication (the Auth stage).

use super::nested;
use crate::prelude::*;

const EVERY_METHOD: &str = "GET,HEAD,PUT,PATCH,POST,DELETE,OPTIONS";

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
    if public {
        out.approximated("a public resource is answered with the caller's origin, not `*`");
    }
    if groups.iter().any(|g| Some(g) != groups.first()) {
        out.approximated("the methods, headers and max age of the first origin group apply to all");
    }
    let first = groups.into_iter().next();
    let first = first.unwrap_or(Group { methods: None, headers: None, exposed: None, max_age: None });
    if first.max_age.is_none() {
        out.approximated("with no `accessControlMaxAge`, preflight answers carry `Access-Control-Max-Age: 1800`");
    }
    out.policy(Stage::Auth, "CORS", |p| {
        p.child("AllowOrigins").text(if public { "*".into() } else { origins.join(",") });
        p.child("AllowMethods").text(first.methods.unwrap_or(EVERY_METHOD.into()));
        let echo = "{request.header.Access-Control-Request-Headers}".to_string();
        p.child("AllowHeaders").text(first.headers.unwrap_or(echo));
        if let Some(exposed) = first.exposed {
            p.child("ExposeHeaders").text(exposed);
        }
        if let Some(max_age) = first.max_age {
            p.child("MaxAge").text(max_age.to_string());
        }
        p.child("AllowCredentials").text(credentials.to_string());
        p.child("GeneratePreflightResponse").text("true");
    });
    Ok(())
}
