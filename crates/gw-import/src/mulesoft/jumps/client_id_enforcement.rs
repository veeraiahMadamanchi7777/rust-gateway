//! MuleSoft `client-id-enforcement` to VerifyAPIKey: the client id is
//! the API key (imported apps keep their client id as their key), read
//! from the header `clientIdExpression` names, or from the user name of
//! HTTP Basic credentials (decoded by BasicAuthentication first).
//! VerifyAPIKey does not check a client secret: when MuleSoft would, the
//! difference is reported, and the secrets are imported with the apps
//! (`config/org/importKeys.json`) for a check added by hand. A refused
//! call carries the `WWW-Authenticate` header MuleSoft documents.

use super::super::expr;
use super::answer;
use crate::prelude::*;

const BASIC: &str = "httpBasicAuthenticationHeader";
const CLIENT_ID: &str = "#[attributes.headers['client_id']]";

/// Decode HTTP Basic credentials; the variable the client id is in.
fn basic(cfg: &mut Fields, out: &mut Out) -> String {
    cfg.covered(&["clientIdExpression", "clientSecretExpression"]);
    out.policy(Stage::Auth, "BasicAuthentication", |p| {
        p.child("Operation").text("Decode");
        p.child("IgnoreUnresolvedVariables").text("true");
        p.child("User").attr("ref", "mulesoft.client_id");
        p.child("Password").attr("ref", "mulesoft.client_secret");
        p.child("Source").text("request.header.Authorization");
    });
    "mulesoft.client_id".into()
}

fn expression(cfg: &mut Fields) -> Result<(String, bool), Skip> {
    let id = cfg.string("clientIdExpression").unwrap_or(CLIENT_ID.into());
    let reason = format!("the clientIdExpression `{id}` is not translated");
    let variable = expr::variable(&id).ok_or(Skip::because(reason))?;
    Ok((variable, cfg.string("clientSecretExpression").is_some()))
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    verify(cfg, out).map(|_| ())
}

/// The client id check, shared with `rate-limiting-sla-based`; the
/// VerifyAPIKey policy's name.
pub fn verify(cfg: &mut Fields, out: &mut Out) -> Result<String, Skip> {
    let origin = cfg.string("credentialsOriginHasHttpBasicAuthenticationHeader");
    let (key, secret, challenge) = match origin.as_deref().unwrap_or("customExpression") {
        BASIC => (basic(cfg, out), true, "Basic realm=\"mule-realm\""),
        "customExpression" => {
            let (key, secret) = expression(cfg)?;
            (key, secret, "Client-ID-Enforcement")
        }
        other => return Err(Skip::because(format!("the credentials origin `{other}` is not translated"))),
    };
    if secret {
        out.approximated(
            "the client secret is not checked: VerifyAPIKey checks the client id (the key) only; \
             the apps' secrets are in config/org/importKeys.json",
        );
    }
    let verify = out.policy(Stage::Auth, "VerifyAPIKey", |p| {
        p.child("APIKey").attr("ref", key);
    });
    let name = verify.name().to_string();
    let failed = format!("verifyapikey.{name}.failed = true");
    answer::header(out, failed, "WWW-Authenticate", challenge);
    Ok(name)
}
