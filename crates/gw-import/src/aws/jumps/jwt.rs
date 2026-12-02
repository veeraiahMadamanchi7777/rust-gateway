//! An HTTP API JWT authorizer to VerifyJWT: the issuer, the first
//! audience, the token from the identity source, and the method's scopes.

use super::verify_jwt::{emit, Check};
use crate::prelude::*;

/// The key set's URI: Cognito's is known; for another issuer AWS reads
/// it from the OpenID discovery document, and the usual place is assumed.
pub fn jwks(issuer: &str, out: &mut Out) -> String {
    let uri = format!("{}/.well-known/jwks.json", issuer.trim_end_matches('/'));
    if !issuer.contains("://cognito-idp.") {
        out.approximated(format!(
            "the key set is read from `{uri}`; AWS finds it through the issuer's OpenID \
             discovery document: check that it is the same"
        ));
    }
    uri
}

/// `$request.header.Authorization` is VerifyJWT's default source.
fn source(identity: &str) -> Result<Option<String>, Skip> {
    if identity.eq_ignore_ascii_case("$request.header.Authorization") {
        return Ok(None);
    }
    let header = identity.strip_prefix("$request.header.");
    let query = identity.strip_prefix("$request.querystring.");
    match (header, query) {
        (Some(name), _) => Ok(Some(format!("request.header.{name}"))),
        (_, Some(name)) => Ok(Some(format!("request.queryparam.{name}"))),
        _ => Err(Skip::because(format!("the identity source `{identity}`"))),
    }
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.covered(&["type"]);
    let identity = cfg.strings("identitySource").unwrap_or_default();
    let identity = identity.first().map_or("$request.header.Authorization", |s| s);
    let source = source(identity)?;
    let mut config = cfg.object("jwtConfiguration").unwrap_or_default();
    let issuer = config.string("issuer").ok_or(Skip::because("no issuer"))?;
    let audiences = config.strings("audience").unwrap_or_default();
    if audiences.len() > 1 {
        out.approximated("only the first `audience` is checked");
    }
    if !audiences.is_empty() {
        out.approximated("AWS also accepts the audience in a `client_id` claim; VerifyJWT checks `aud`");
    }
    let scopes = cfg.strings("scopes").unwrap_or_default();
    let jwks = jwks(&issuer, out);
    let audience = audiences.into_iter().next();
    emit(out, Check { issuer, jwks, audience, source, scopes });
    Ok(())
}
