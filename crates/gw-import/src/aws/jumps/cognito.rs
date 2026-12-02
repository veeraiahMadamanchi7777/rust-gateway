//! A REST API Cognito user pool authorizer to VerifyJWT: the pool's
//! issuer (`https://cognito-idp.<region>.amazonaws.com/<pool id>`, from
//! its ARN) and its key set, the token from the header the scheme names,
//! and the method's scopes.

use super::verify_jwt::{emit, Check};
use crate::prelude::*;

/// `arn:aws:cognito-idp:<region>:<account>:userpool/<pool id>` to the
/// pool's issuer.
fn issuer(arn: &str) -> Result<String, Skip> {
    let refuse = || Skip::because(format!("`{arn}` is not a user pool ARN"));
    let parts: Vec<&str> = arn.split(':').collect();
    let [_, _, "cognito-idp", region, _, pool] = parts[..] else {
        return Err(refuse());
    };
    let id = pool.strip_prefix("userpool/").ok_or_else(refuse)?;
    Ok(format!("https://cognito-idp.{region}.amazonaws.com/{id}"))
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.covered(&["type"]);
    cfg.defaults(&[("authorizerResultTtlInSeconds", "300")]);
    let arns = cfg.strings("providerARNs").unwrap_or_default();
    let arn = arns.first().ok_or(Skip::because("no user pool"))?;
    if arns.len() > 1 {
        return Err(Skip::because("an authorizer of several user pools"));
    }
    let issuer = issuer(arn)?;
    let header = cfg.string("header").unwrap_or("Authorization".into());
    let source = Some(format!("request.header.{header}"));
    let scopes = cfg.strings("scopes").unwrap_or_default();
    let jwks = format!("{issuer}/.well-known/jwks.json");
    let check = Check {
        issuer,
        jwks,
        audience: None,
        source,
        scopes,
    };
    emit(out, check);
    Ok(())
}
