//! What the JWT and Cognito authorizers share: VerifyJWT against the
//! issuer's key set, then, when the method lists scopes, a RaiseFault
//! with AWS's 403 when the token's `scope` claim holds none of them.

use crate::prelude::*;

/// One token check.
pub struct Check {
    pub issuer: String,
    pub jwks: String,
    pub audience: Option<String>,
    /// The variable holding the token; `None` for the `Authorization`
    /// header's bearer token, VerifyJWT's default.
    pub source: Option<String>,
    pub scopes: Vec<String>,
}

/// `(.* )?(a|b)( .*)?`: a space-separated list holding one of `scopes`.
fn scope_pattern(scopes: &[String]) -> String {
    let escape = |s: &String| {
        let special = |c: char| "\\.+*?()[]{}|^$".contains(c);
        s.chars()
            .flat_map(|c| match special(c) {
                true => vec!['\\', c],
                false => vec![c],
            })
            .collect::<String>()
    };
    let any: Vec<String> = scopes.iter().map(escape).collect();
    format!("(.* )?({})( .*)?", any.join("|"))
}

fn forbidden(p: &mut Node) {
    let set = p.path("FaultResponse/Set");
    set.child("Payload")
        .attr("contentType", "application/json")
        .attr("variablePrefix", "@")
        .attr("variableSuffix", "#")
        .text(r#"{"message":"Forbidden"}"#);
    set.child("StatusCode").text("403");
    set.child("ReasonPhrase").text("Forbidden");
    p.child("IgnoreUnresolvedVariables").text("true");
}

/// VerifyJWT, and the scope check when there are scopes.
pub fn emit(out: &mut Out, check: Check) {
    let verify = out
        .policy(Stage::Auth, "VerifyJWT", |p| {
            p.child("Algorithm").text("RS256");
            if let Some(source) = &check.source {
                p.child("Source").text(source);
            }
            p.path("PublicKey/JWKS").attr("uri", &check.jwks);
            p.child("Issuer").text(&check.issuer);
            if let Some(audience) = &check.audience {
                p.child("Audience").text(audience);
            }
        })
        .name()
        .to_string();
    if check.scopes.is_empty() {
        return;
    }
    let pattern = scope_pattern(&check.scopes);
    let condition = format!("NOT (jwt.{verify}.claim.scope ~~ \"{pattern}\")");
    out.policy_if(Stage::Auth, "RaiseFault", condition, forbidden);
}
