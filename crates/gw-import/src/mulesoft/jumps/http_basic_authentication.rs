//! MuleSoft `http-basic-authentication` (Basic Authentication: Simple)
//! to the pattern Apigee uses for it (gap G2 in MIGRATION-KITS.md):
//! BasicAuthentication decodes the `Authorization` header, a
//! KeyValueMapOperations policy reads the expected user name and
//! password from a key value map (secrets stay in the config files), and
//! a RaiseFault answers 401 with `WWW-Authenticate` when they differ, as
//! MuleSoft documents.

use super::answer;
use super::jwt_validation::fingerprint;
use crate::prelude::*;

const USER: &str = "mulesoft.basic.user";
const PASSWORD: &str = "mulesoft.basic.password";
const CHALLENGE: &str = "Basic realm=\"mule-realm\"";

/// `username` or `password`; a `$NAME` value is the gateway's
/// environment variable, kept as it is with the difference stated.
fn credential(cfg: &mut Fields, name: &str, out: &mut Out) -> Result<String, Skip> {
    let value = cfg.string(name).ok_or(Skip::because(format!("it has no `{name}`")))?;
    if value.starts_with('$') {
        out.approximated(format!(
            "`{name}` is the environment variable `{value}` of the gateway: put its value in the key value map by hand"
        ));
    }
    Ok(value)
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let user = credential(cfg, "username", out)?;
    let password = credential(cfg, "password", out)?;
    let map = format!("mulesoft-basic-{}", fingerprint(&format!("{user}:{password}")));
    let stored = format!("private.mulesoft_basic_{}", fingerprint(&map));
    let entries = vec![("username".into(), user), ("password".into(), password)];
    out.config(Record::Kvm(map.clone(), entries));
    let decode = out.policy(Stage::Auth, "BasicAuthentication", |p| {
        p.child("Operation").text("Decode");
        p.child("IgnoreUnresolvedVariables").text("true");
        p.child("User").attr("ref", USER);
        p.child("Password").attr("ref", PASSWORD);
        p.child("Source").text("request.header.Authorization");
    });
    let decode = decode.name().to_string();
    out.policy(Stage::Auth, "KeyValueMapOperations", |p| {
        p.attr("mapIdentifier", &map);
        p.child("Scope").text("environment");
        for entry in ["username", "password"] {
            let get = p.child("Get").attr("assignTo", format!("{stored}_{entry}"));
            get.path("Key/Parameter").text(entry);
        }
    });
    let refused = format!(
        "{USER} = null or {USER} != {stored}_username or {PASSWORD} != {stored}_password"
    );
    out.policy_if(Stage::Auth, "RaiseFault", refused, |p| {
        let set = p.path("FaultResponse/Set");
        set.path("Headers/Header").attr("name", "WWW-Authenticate").text(CHALLENGE);
        set.child("StatusCode").text("401");
        set.child("ReasonPhrase").text("Unauthorized");
        p.child("IgnoreUnresolvedVariables").text("true");
    });
    let malformed = format!("BasicAuthentication.{decode}.failed = true");
    answer::status(out, malformed, 401, "Unauthorized");
    Ok(())
}
